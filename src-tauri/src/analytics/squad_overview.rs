use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};

use crate::catalog::CatalogStore;
use crate::db::Database;
use crate::db::models::LineupSlotSnapshot;
use crate::error::AppResult;

use super::dto::{
    DistanceColumnDto, RunTier, SampleWindow, SquadOverviewDto, TeamFormBannerDto, TeamRunPoint,
    TeamSeries, UmaSquadCardDto, UmaStatusFlag,
};
use super::stats::{
    build_range_capsules, compute_swing_pct, distance_label, format_rate_pct, normalize_fair_score,
    normalize_fair_score_with_penalty, percentile_sorted, running_style_label,
};

/// Returns `(latest_opp_bonus_rate, latest_support_card_bonus)` from the most recent match.
/// Subtracts unscaled `flat_penalty_score` (<= 0) from `raw_score_total` so Rushed deductions
/// do not drag down the estimated opponent rating bonus multiplier.
pub fn latest_score_reference(conn: &Connection) -> AppResult<(f64, i64)> {
    let latest: Option<(i64, i64)> = conn
        .query_row(
            "SELECT id, support_card_bonus FROM matches ORDER BY captured_at DESC, id DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((match_id, support_bonus)) = latest else {
        return Ok((1.83, 0));
    };
    let (clean_raw_sum, base_sum): (i64, i64) = conn.query_row(
        "SELECT COALESCE(SUM(raw_score_total - flat_penalty_score), 0),
                COALESCE(SUM(base_score_total), 0)
         FROM uma_race_entries
         WHERE match_id = ?1 AND is_ace = 0",
        params![match_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let opp_rate = if base_sum > 0 {
        ((clean_raw_sum as f64 / base_sum as f64) - 1.0 - (support_bonus as f64) / 10000.0)
            .clamp(0.0, 5.0)
    } else {
        1.83
    };
    Ok((opp_rate, support_bonus))
}

enum WindowCte {
    CurrentLineup(String),
    LastN(u32),
    AllTime,
}

impl WindowCte {
    fn cte_sql(&self) -> &'static str {
        match self {
            WindowCte::CurrentLineup(_) => {
                "WITH selected_matches(id) AS (
                    SELECT m.id FROM matches m
                    JOIN lineup_epochs e ON e.id = m.lineup_epoch_id
                    WHERE e.lineup_hash = ?1
                 )"
            }
            WindowCte::LastN(_) => {
                "WITH selected_matches(id) AS (
                    SELECT id FROM matches ORDER BY captured_at DESC, id DESC LIMIT ?1
                 )"
            }
            WindowCte::AllTime => "WITH selected_matches(id) AS (SELECT id FROM matches)",
        }
    }
}

fn resolve_window_cte(conn: &Connection, window: SampleWindow) -> AppResult<Option<WindowCte>> {
    match window {
        SampleWindow::CurrentLineup => {
            let latest_hash: Option<String> = conn
                .query_row(
                    "SELECT lineup_hash FROM lineup_epochs ORDER BY id DESC LIMIT 1",
                    [],
                    |r| r.get(0),
                )
                .optional()?;
            Ok(latest_hash.map(WindowCte::CurrentLineup))
        }
        SampleWindow::LastN(n) => Ok(Some(WindowCte::LastN(n))),
        SampleWindow::AllTime => Ok(Some(WindowCte::AllTime)),
    }
}

fn fetch_latest_lineup_slots(conn: &Connection) -> AppResult<Vec<LineupSlotSnapshot>> {
    let json_opt: Option<String> = conn
        .query_row(
            "SELECT lineup_json FROM lineup_epochs ORDER BY id DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?;
    match json_opt {
        Some(json) => Ok(serde_json::from_str(&json).unwrap_or_default()),
        None => Ok(Vec::new()),
    }
}

fn empty_squad_overview(window: SampleWindow, latest_bonus: i64) -> SquadOverviewDto {
    SquadOverviewDto {
        window,
        has_data: false,
        latest_support_card_bonus: latest_bonus,
        banner: TeamFormBannerDto {
            avg_adjusted_score: 0,
            p10_score: 0,
            p90_score: 0,
            delta_vs_prev_window: None,
            total_matches: 0,
            non_parfait_matches: 0,
            parfait_matches: 0,
            series: TeamSeries::Individual(Vec::new()),
        },
        distances: (1..=5u8)
            .map(|d| DistanceColumnDto {
                distance_type: d,
                distance_label: distance_label(d).to_string(),
                avg_round_score: 0,
                style_comp_tag: String::new(),
                issue_count: 0,
                umas: Vec::new(),
            })
            .collect(),
    }
}

pub fn query_squad_overview(
    db: &Database,
    catalog: &CatalogStore,
    window: SampleWindow,
) -> AppResult<SquadOverviewDto> {
    let conn = db.conn()?;
    let (opp_rate, latest_bonus) = latest_score_reference(&conn)?;
    let Some(cte) = resolve_window_cte(&conn, window)? else {
        return Ok(empty_squad_overview(window, latest_bonus));
    };

    // Load fair match-level totals (pure base without Ace bias) normalized to latest reference
    let mut raw_runs: Vec<(i64, i64, u32, bool)> = Vec::new();
    {
        let sql = format!(
            "{}
             SELECT m.id, m.captured_at,
                    COALESCE((SELECT SUM(e.base_score_total) FROM uma_race_entries e WHERE e.match_id = m.id), 0)
                    + COALESCE((SELECT SUM(r.base_team_bonus) FROM match_rounds r WHERE r.match_id = m.id), 0) AS fair_base_total,
                    COALESCE((SELECT SUM(e.flat_penalty_score) FROM uma_race_entries e WHERE e.match_id = m.id), 0) AS flat_penalty_total,
                    m.used_parfait
             FROM matches m
             JOIN selected_matches sm ON sm.id = m.id
             ORDER BY m.captured_at ASC, m.id ASC",
            cte.cte_sql()
        );
        let mut stmt = conn.prepare(&sql)?;
        let map_row = |r: &rusqlite::Row<'_>| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)? != 0,
            ))
        };
        let rows: Vec<_> = match &cte {
            WindowCte::CurrentLineup(h) => stmt
                .query_map(params![h], map_row)?
                .collect::<Result<_, _>>()?,
            WindowCte::LastN(n) => stmt
                .query_map(params![n], map_row)?
                .collect::<Result<_, _>>()?,
            WindowCte::AllTime => stmt.query_map([], map_row)?.collect::<Result<_, _>>()?,
        };
        for (mid, cap_at, base_total, penalty_total, parfait) in rows {
            let adj =
                normalize_fair_score_with_penalty(base_total, penalty_total, opp_rate, latest_bonus);
            raw_runs.push((mid, cap_at, adj, parfait));
        }
    }

    if raw_runs.is_empty() {
        return Ok(empty_squad_overview(window, latest_bonus));
    }

    let mut clean_scores: Vec<f64> = raw_runs
        .iter()
        .filter(|r| !r.3)
        .map(|r| r.2 as f64)
        .collect();
    let parfait_matches = raw_runs.iter().filter(|r| r.3).count() as u32;
    let non_parfait_matches = raw_runs.len() as u32 - parfait_matches;
    if clean_scores.is_empty() {
        clean_scores = raw_runs.iter().map(|r| r.2 as f64).collect();
    }
    clean_scores.sort_by(|a, b| a.total_cmp(b));

    let avg_score = if clean_scores.is_empty() {
        0.0
    } else {
        clean_scores.iter().sum::<f64>() / (clean_scores.len() as f64)
    };
    let p10_score = percentile_sorted(&clean_scores, 0.10);
    let p90_score = percentile_sorted(&clean_scores, 0.90);

    let run_points: Vec<TeamRunPoint> = raw_runs
        .iter()
        .map(|&(mid, cap_at, adj, parfait)| {
            let f = adj as f64;
            let tier = if f >= p90_score && p90_score > avg_score {
                RunTier::HighRoll
            } else if f <= p10_score && p10_score < avg_score {
                RunTier::Bust
            } else {
                RunTier::Normal
            };
            TeamRunPoint {
                match_id: mid,
                captured_at: cap_at,
                adj_total_score: adj,
                used_parfait: parfait,
                tier,
            }
        })
        .collect();

    let delta_vs_prev_window = if run_points.len() >= 10 {
        let half = run_points.len() / 2;
        let prev_clean: Vec<f64> = run_points[..half]
            .iter()
            .filter(|r| !r.used_parfait)
            .map(|r| r.adj_total_score as f64)
            .collect();
        let curr_clean: Vec<f64> = run_points[half..]
            .iter()
            .filter(|r| !r.used_parfait)
            .map(|r| r.adj_total_score as f64)
            .collect();
        if !prev_clean.is_empty() && !curr_clean.is_empty() {
            let pm = prev_clean.iter().sum::<f64>() / (prev_clean.len() as f64);
            let cm = curr_clean.iter().sum::<f64>() / (curr_clean.len() as f64);
            Some((cm - pm).round() as i32)
        } else {
            None
        }
    } else {
        None
    };

    let series = if run_points.len() <= 45 {
        TeamSeries::Individual(run_points)
    } else {
        TeamSeries::Buckets(build_range_capsules(&run_points, 40))
    };

    // Load entries for the selected matches (non-parfait preferred, fallback to all if only parfait)
    struct EntryRow {
        distance_type: u8,
        trained_chara_id: i64,
        chara_id: u32,
        running_style: u8,
        is_ace: bool,
        finish_order: u8,
        unique_procced: bool,
        hit_zero_hp: bool,
        adj_score: u32,
    }

    let mut entries_by_uma: HashMap<(u8, i64), Vec<EntryRow>> = HashMap::new();
    {
        let sql = format!(
            "{}
             SELECT e.distance_type, e.trained_chara_id, e.chara_id, e.running_style, e.is_ace,
                    e.finish_order, e.unique_procced, e.hit_zero_hp, e.base_score_total,
                    e.flat_penalty_score, e.used_parfait
             FROM uma_race_entries e
             JOIN selected_matches sm ON sm.id = e.match_id",
            cte.cte_sql()
        );
        let mut stmt = conn.prepare(&sql)?;
        let map_row = |r: &rusqlite::Row<'_>| {
            let base_total: i64 = r.get(8)?;
            let flat_penalty: i64 = r.get(9)?;
            let is_ace = r.get::<_, i64>(4)? != 0;
            let adj_score =
                normalize_fair_score_with_penalty(base_total, flat_penalty, opp_rate, latest_bonus);
            Ok((
                EntryRow {
                    distance_type: r.get::<_, u8>(0)?,
                    trained_chara_id: r.get::<_, i64>(1)?,
                    chara_id: r.get::<_, u32>(2)?,
                    running_style: r.get::<_, u8>(3)?,
                    is_ace,
                    finish_order: r.get::<_, u8>(5)?,
                    unique_procced: r.get::<_, i64>(6)? != 0,
                    hit_zero_hp: r.get::<_, i64>(7)? != 0,
                    adj_score,
                },
                r.get::<_, i64>(10)? != 0,
            ))
        };
        let rows: Vec<_> = match &cte {
            WindowCte::CurrentLineup(h) => stmt
                .query_map(params![h], map_row)?
                .collect::<Result<_, _>>()?,
            WindowCte::LastN(n) => stmt
                .query_map(params![n], map_row)?
                .collect::<Result<_, _>>()?,
            WindowCte::AllTime => stmt.query_map([], map_row)?.collect::<Result<_, _>>()?,
        };
        for (entry, parfait) in rows {
            if !parfait || non_parfait_matches == 0 {
                entries_by_uma
                    .entry((entry.distance_type, entry.trained_chara_id))
                    .or_default()
                    .push(entry);
            }
        }
    }

    // Round style_comp_tag & team bonus averages per distance
    let mut round_comp_by_dist: HashMap<u8, (String, u32)> = HashMap::new();
    {
        let sql = format!(
            "{}
             SELECT r.distance_type, r.style_comp_tag, r.base_team_bonus
             FROM match_rounds r
             JOIN selected_matches sm ON sm.id = r.match_id
             ORDER BY r.id DESC",
            cte.cte_sql()
        );
        let mut stmt = conn.prepare(&sql)?;
        let mut bonus_acc: HashMap<u8, (i64, u32)> = HashMap::new();
        let map_row = |r: &rusqlite::Row<'_>| {
            Ok((
                r.get::<_, u8>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        };
        let rows: Vec<_> = match &cte {
            WindowCte::CurrentLineup(h) => stmt
                .query_map(params![h], map_row)?
                .collect::<Result<_, _>>()?,
            WindowCte::LastN(n) => stmt
                .query_map(params![n], map_row)?
                .collect::<Result<_, _>>()?,
            WindowCte::AllTime => stmt.query_map([], map_row)?.collect::<Result<_, _>>()?,
        };
        for (d, tag, bonus) in rows {
            round_comp_by_dist.entry(d).or_insert((tag, 0));
            let acc = bonus_acc.entry(d).or_insert((0, 0));
            acc.0 += bonus;
            acc.1 += 1;
        }
        for (d, (sum, cnt)) in bonus_acc {
            if let Some(entry) = round_comp_by_dist.get_mut(&d) {
                let avg_team_bonus = if cnt > 0 {
                    normalize_fair_score(sum / (cnt as i64), opp_rate, latest_bonus)
                } else {
                    0
                };
                entry.1 = avg_team_bonus;
            }
        }
    }

    // Active lineup slots (ensures 3 Umas per distance in current roster order)
    let latest_slots = fetch_latest_lineup_slots(&conn)?;
    let mut distances = Vec::with_capacity(5);

    for d in 1..=5u8 {
        let mut slot_list: Vec<(i64, u32, u32, u8, bool)> = latest_slots
            .iter()
            .filter(|s| s.distance_type == d)
            .map(|s| {
                (
                    s.trained_chara_id,
                    s.card_id,
                    s.chara_id,
                    s.running_style,
                    s.is_ace,
                )
            })
            .collect();

        // Fallback if window has entries not matching latest_slots
        if slot_list.is_empty() {
            for (&(dist, tid), rows) in &entries_by_uma {
                if dist == d
                    && let Some(first) = rows.first()
                {
                    slot_list.push((tid, 0, first.chara_id, first.running_style, first.is_ace));
                }
            }
        }

        slot_list.sort_by(|a, b| b.4.cmp(&a.4).then_with(|| a.0.cmp(&b.0)));
        slot_list.truncate(3);

        // Compute raw averages first so we can flag Underperforming vs teammates
        struct RawCardCalc {
            tid: i64,
            card_id: u32,
            chara_id: u32,
            style: u8,
            is_ace: bool,
            races: u32,
            mean: f64,
            p10: f64,
            p90: f64,
            swing: f64,
            unique_procced_cnt: usize,
            unique_rate: f64,
            avg_finish: f64,
            podium_cnt: usize,
            podium_rate: f64,
            zero_hp_cnt: usize,
            zero_hp_rate: f64,
        }

        let mut calcs = Vec::with_capacity(slot_list.len());
        for (tid, mut card_id, chara_id, style, is_ace) in slot_list {
            if card_id == 0 {
                card_id = conn
                    .query_row(
                        "SELECT card_id FROM trained_uma_snapshots WHERE trained_chara_id = ?1",
                        params![tid],
                        |r| r.get::<_, u32>(0),
                    )
                    .unwrap_or(0);
            }
            let rows = entries_by_uma.get(&(d, tid));
            if let Some(list) = rows {
                let n = list.len() as u32;
                let mut scores: Vec<f64> = list.iter().map(|e| e.adj_score as f64).collect();
                scores.sort_by(|a, b| a.total_cmp(b));
                let mean = scores.iter().sum::<f64>() / (n as f64);
                let p10 = percentile_sorted(&scores, 0.10);
                let p90 = percentile_sorted(&scores, 0.90);
                let swing = compute_swing_pct(p10, p90, mean);
                let unique_procced_cnt = list.iter().filter(|e| e.unique_procced).count();
                let unique_rate = unique_procced_cnt as f64 / (n as f64);
                let avg_finish =
                    list.iter().map(|e| e.finish_order as f64).sum::<f64>() / (n as f64);
                let podium_cnt = list.iter().filter(|e| e.finish_order <= 3).count();
                let podium_rate = podium_cnt as f64 / (n as f64);
                let zero_hp_cnt = list.iter().filter(|e| e.hit_zero_hp).count();
                let zero_hp_rate = zero_hp_cnt as f64 / (n as f64);

                calcs.push(RawCardCalc {
                    tid,
                    card_id,
                    chara_id,
                    style,
                    is_ace,
                    races: n,
                    mean,
                    p10,
                    p90,
                    swing,
                    unique_procced_cnt,
                    unique_rate,
                    avg_finish,
                    podium_cnt,
                    podium_rate,
                    zero_hp_cnt,
                    zero_hp_rate,
                });
            }
        }

        let max_mean = calcs.iter().map(|c| c.mean).fold(0.0_f64, f64::max);
        let mut issue_count = 0u32;
        let mut umas = Vec::with_capacity(calcs.len());

        for (idx, c) in calcs.iter().enumerate() {
            let teammates_mean = {
                let others: Vec<f64> = calcs
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != idx)
                    .map(|(_, o)| o.mean)
                    .collect();
                if others.is_empty() {
                    c.mean
                } else {
                    others.iter().sum::<f64>() / (others.len() as f64)
                }
            };

            let status_flag = if c.races < 10 {
                UmaStatusFlag::LowSample
            } else if (teammates_mean > 0.0 && c.mean <= teammates_mean * 0.85)
                || c.avg_finish >= 5.5
            {
                issue_count += 1;
                UmaStatusFlag::Underperforming
            } else if c.swing >= 25.0 {
                issue_count += 1;
                UmaStatusFlag::Volatile
            } else if (c.mean - max_mean).abs() < 1.0 && c.podium_rate >= 0.65 {
                UmaStatusFlag::Carry
            } else {
                UmaStatusFlag::Solid
            };

            let primary_tag = if c.races < 10 {
                format!("{} runs", c.races)
            } else if c.zero_hp_rate >= 0.20 {
                format!("0 HP {}", format_rate_pct(c.zero_hp_cnt, c.races as usize))
            } else if c.unique_rate < 0.60 {
                format!(
                    "Unique {}",
                    format_rate_pct(c.unique_procced_cnt, c.races as usize)
                )
            } else if c.swing >= 25.0 {
                format!("Swing ±{:.0}%", c.swing)
            } else if matches!(status_flag, UmaStatusFlag::Carry) {
                format!("Podium {}", format_rate_pct(c.podium_cnt, c.races as usize))
            } else {
                format!(
                    "Unique {}",
                    format_rate_pct(c.unique_procced_cnt, c.races as usize)
                )
            };

            let (name, color_main) = catalog.chara_name_and_color(c.chara_id);

            umas.push(UmaSquadCardDto {
                trained_chara_id: c.tid,
                card_id: c.card_id,
                chara_id: c.chara_id,
                name,
                color_main,
                running_style: c.style,
                running_style_label: running_style_label(c.style).to_string(),
                is_ace: c.is_ace,
                races_count: c.races,
                avg_adjusted_score: c.mean.round() as u32,
                p10_score: c.p10.round() as u32,
                p90_score: c.p90.round() as u32,
                swing_pct: (c.swing * 10.0).round() / 10.0,
                unique_proc_rate: (c.unique_rate * 1000.0).round() / 10.0,
                avg_finish: (c.avg_finish * 10.0).round() / 10.0,
                podium_rate: (c.podium_rate * 1000.0).round() / 10.0,
                status_flag,
                primary_tag,
            });
        }

        let (style_comp_tag, avg_team_bonus) = round_comp_by_dist
            .get(&d)
            .cloned()
            .unwrap_or_else(|| (String::new(), 0));
        let avg_round_score =
            umas.iter().map(|u| u.avg_adjusted_score).sum::<u32>() + avg_team_bonus;

        distances.push(DistanceColumnDto {
            distance_type: d,
            distance_label: distance_label(d).to_string(),
            avg_round_score,
            style_comp_tag,
            issue_count,
            umas,
        });
    }

    Ok(SquadOverviewDto {
        window,
        has_data: true,
        latest_support_card_bonus: latest_bonus,
        banner: TeamFormBannerDto {
            avg_adjusted_score: avg_score.round() as u32,
            p10_score: p10_score.round() as u32,
            p90_score: p90_score.round() as u32,
            delta_vs_prev_window,
            total_matches: raw_runs.len() as u32,
            non_parfait_matches,
            parfait_matches,
            series,
        },
        distances,
    })
}

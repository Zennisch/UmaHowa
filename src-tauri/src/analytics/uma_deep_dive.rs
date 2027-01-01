use std::collections::{HashMap, HashSet};

use rusqlite::params;

use crate::catalog::CatalogStore;
use crate::db::Database;
use crate::db::models::{EquippedSkill, LineupSlotSnapshot};
use crate::error::{AppError, AppResult};

use super::dto::{
    ArchetypePlaybookRowDto, ConsistencySummaryDto, DataObservationDto, PlaybookStyleFilter,
    ScoreChartDto, SkillAuditRowDto, TeammateScoreBreakdownDto, UmaDeepDiveDto, UmaProfileDto,
    UmaRunBarDto, UmaSnapshotRowDto,
};
use super::snapshot_diff::compute_snapshot_diff;
use super::squad_overview::latest_score_reference;
use super::stats::{
    build_score_histogram, compute_swing_pct, distance_label, normalize_fair_score,
    normalize_fair_score_with_penalty, percentile_sorted, running_style_label,
};

pub fn query_uma_deep_dive(
    db: &Database,
    catalog: &CatalogStore,
    trained_chara_id: i64,
    distance_type: u8,
    playbook_filter: PlaybookStyleFilter,
) -> AppResult<UmaDeepDiveDto> {
    let conn = db.conn()?;
    let (opp_rate, latest_bonus) = latest_score_reference(&conn)?;

    // 1. Load snapshot metadata
    let (card_id, chara_id, spd, sta, pow, guts, wiz, apt_json, eq_skills_json) = conn
        .query_row(
            "SELECT card_id, chara_id, speed, stamina, power, guts, wiz, aptitudes_json, equipped_skills_json
             FROM trained_uma_snapshots WHERE trained_chara_id = ?1",
            params![trained_chara_id],
            |r| {
                Ok((
                    r.get::<_, u32>(0)?,
                    r.get::<_, u32>(1)?,
                    r.get::<_, u16>(2)?,
                    r.get::<_, u16>(3)?,
                    r.get::<_, u16>(4)?,
                    r.get::<_, u16>(5)?,
                    r.get::<_, u16>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, String>(8)?,
                ))
            },
        )
        .map_err(|e| AppError::Ingest(format!("Snapshot {trained_chara_id} not found: {e}")))?;

    let aptitudes: Vec<u8> = serde_json::from_str(&apt_json).unwrap_or_default();
    let equipped_skills: Vec<EquippedSkill> =
        serde_json::from_str(&eq_skills_json).unwrap_or_default();
    let equipped_set: HashSet<u32> = equipped_skills.iter().map(|s| s.id).collect();
    let (name, color_main) = catalog.chara_name_and_color(chara_id);

    // 2. Load ALL non-parfait race entries for this trained_chara_id on this distance (fallback to all if only parfait)
    struct EntrySample {
        match_id: i64,
        captured_at: i64,
        running_style: u8,
        same_style_count: u8,
        is_ace: bool,
        finish_order: u8,
        hit_zero_hp: bool,
        is_late_start: bool,
        unique_procced: bool,
        flat_penalty_score: i32,
        adj_score: u32,
    }

    let load_samples = |include_parfait: bool| -> AppResult<Vec<EntrySample>> {
        let mut out = Vec::new();
        let mut stmt = conn.prepare(
            "SELECT match_id, captured_at, running_style, same_style_count, is_ace,
                    finish_order, hit_zero_hp, is_late_start, unique_procced,
                    base_score_total, flat_penalty_score
             FROM uma_race_entries
             WHERE trained_chara_id = ?1 AND distance_type = ?2 AND (?3 = 1 OR used_parfait = 0)
             ORDER BY captured_at ASC, id ASC",
        )?;
        let rows = stmt.query_map(
            params![trained_chara_id, distance_type, i64::from(include_parfait)],
            |r| {
                let is_ace = r.get::<_, i64>(4)? != 0;
                let base_total: i64 = r.get(9)?;
                let flat_penalty: i64 = r.get(10)?;
                Ok(EntrySample {
                    match_id: r.get(0)?,
                    captured_at: r.get(1)?,
                    running_style: r.get(2)?,
                    same_style_count: r.get(3)?,
                    is_ace,
                    finish_order: r.get(5)?,
                    hit_zero_hp: r.get::<_, i64>(6)? != 0,
                    is_late_start: r.get::<_, i64>(7)? != 0,
                    unique_procced: r.get::<_, i64>(8)? != 0,
                    flat_penalty_score: flat_penalty as i32,
                    adj_score: normalize_fair_score_with_penalty(
                        base_total,
                        flat_penalty,
                        opp_rate,
                        latest_bonus,
                    ),
                })
            },
        )?;
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    };

    let mut include_parfait_fallback = false;
    let mut samples = load_samples(false)?;
    if samples.is_empty() {
        samples = load_samples(true)?;
        include_parfait_fallback = !samples.is_empty();
    }

    let total_runs = samples.len() as u32;
    let running_style = samples.last().map(|s| s.running_style).unwrap_or(1);
    let is_ace = samples.last().is_some_and(|s| s.is_ace);

    let mut sorted_scores: Vec<f64> = samples.iter().map(|s| s.adj_score as f64).collect();
    sorted_scores.sort_by(|a, b| a.total_cmp(b));
    let mean_score = if total_runs > 0 {
        sorted_scores.iter().sum::<f64>() / (total_runs as f64)
    } else {
        0.0
    };
    let p10 = percentile_sorted(&sorted_scores, 0.10);
    let p90 = percentile_sorted(&sorted_scores, 0.90);
    let swing_pct = compute_swing_pct(p10, p90, mean_score);

    let avg_finish = if total_runs > 0 {
        samples.iter().map(|s| s.finish_order as f64).sum::<f64>() / (total_runs as f64)
    } else {
        0.0
    };
    let podium_rate = if total_runs > 0 {
        (samples.iter().filter(|s| s.finish_order <= 3).count() as f64 / (total_runs as f64))
            * 100.0
    } else {
        0.0
    };

    let procced_scores: Vec<u32> = samples
        .iter()
        .filter(|s| s.unique_procced)
        .map(|s| s.adj_score)
        .collect();
    let missed_scores: Vec<u32> = samples
        .iter()
        .filter(|s| !s.unique_procced)
        .map(|s| s.adj_score)
        .collect();
    let unique_procced_avg = if procced_scores.is_empty() {
        0
    } else {
        (procced_scores.iter().map(|&x| x as u64).sum::<u64>() / procced_scores.len() as u64) as u32
    };
    let unique_missed_avg = if missed_scores.is_empty() {
        0
    } else {
        (missed_scores.iter().map(|&x| x as u64).sum::<u64>() / missed_scores.len() as u64) as u32
    };

    // Histogram + last 45 runs
    let hist_input: Vec<(u32, bool)> = samples
        .iter()
        .map(|s| (s.adj_score, s.unique_procced))
        .collect();
    let histogram = build_score_histogram(&hist_input);
    let recent_start = samples.len().saturating_sub(45);
    let recent_runs: Vec<UmaRunBarDto> = samples[recent_start..]
        .iter()
        .map(|s| UmaRunBarDto {
            match_id: s.match_id,
            captured_at: s.captured_at,
            adj_score: s.adj_score,
            unique_procced: s.unique_procced,
            finish_order: s.finish_order,
            flat_penalty_score: s.flat_penalty_score,
        })
        .collect();

    // 3. Deterministic Data Observations (only when N >= 10)
    let mut observations = Vec::new();
    if total_runs >= 10 {
        let overlap_count = samples.iter().filter(|s| s.same_style_count >= 2).count();
        if overlap_count * 2 >= samples.len() {
            // Check how often this Uma leads her same-style group at mid-race (pure SQL subquery)
            let mut my_mid_leads = 0u32;
            let mut valid_mid = 0u32;
            let mut stmt = conn.prepare(
                "SELECT e2.round_id, e2.trained_chara_id, e2.mid_race_order
                 FROM uma_race_entries e2
                 WHERE e2.round_id IN (
                     SELECT round_id FROM uma_race_entries
                     WHERE trained_chara_id = ?1 AND distance_type = ?2
                       AND (?3 = 1 OR used_parfait = 0) AND same_style_count >= 2
                 )
                   AND e2.running_style = ?4
                   AND e2.mid_race_order IS NOT NULL",
            )?;
            let mut by_round: HashMap<i64, Vec<(i64, u8)>> = HashMap::new();
            let rows = stmt.query_map(
                params![
                    trained_chara_id,
                    distance_type,
                    i64::from(include_parfait_fallback),
                    running_style
                ],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, u8>(2)?)),
            )?;
            for row in rows {
                let (rid, tid, mo) = row?;
                by_round.entry(rid).or_default().push((tid, mo));
            }
            for (_rid, group) in by_round {
                if let Some(&(leader_tid, _)) = group.iter().min_by_key(|x| x.1) {
                    valid_mid += 1;
                    if leader_tid == trained_chara_id {
                        my_mid_leads += 1;
                    }
                }
            }
            if valid_mid > 0 {
                let pct = (my_mid_leads as f64 / valid_mid as f64) * 100.0;
                observations.push(DataObservationDto {
                    badge: format!("DUAL {}", running_style_label(running_style)),
                    severity: "warn".to_string(),
                    text: format!(
                        "Leads same-style group at Mid-race in {pct:.0}% of {valid_mid} overlap runs"
                    ),
                });
            }
        }

        let unique_rate = procced_scores.len() as f64 / (total_runs as f64);
        if unique_rate < 0.60 && !procced_scores.is_empty() && !missed_scores.is_empty() {
            let procced_fin = samples
                .iter()
                .filter(|s| s.unique_procced)
                .map(|s| s.finish_order as f64)
                .sum::<f64>()
                / (procced_scores.len() as f64);
            let missed_fin = samples
                .iter()
                .filter(|s| !s.unique_procced)
                .map(|s| s.finish_order as f64)
                .sum::<f64>()
                / (missed_scores.len() as f64);
            let diff_pts = unique_procced_avg as i32 - unique_missed_avg as i32;
            observations.push(DataObservationDto {
                badge: "UNIQUE MISS".to_string(),
                severity: "danger".to_string(),
                text: format!(
                    "Avg finish drops {procced_fin:.1} -> {missed_fin:.1} (-{} pts in {:.0}% runs)",
                    diff_pts.abs(),
                    (1.0 - unique_rate) * 100.0
                ),
            });
        }

        let zero_hp_runs: Vec<&EntrySample> = samples.iter().filter(|s| s.hit_zero_hp).collect();
        let zero_hp_rate = zero_hp_runs.len() as f64 / (total_runs as f64);
        if zero_hp_rate >= 0.20 {
            let z_fin = zero_hp_runs
                .iter()
                .map(|s| s.finish_order as f64)
                .sum::<f64>()
                / (zero_hp_runs.len() as f64);
            observations.push(DataObservationDto {
                badge: "0 HP DRAIN".to_string(),
                severity: "danger".to_string(),
                text: format!(
                    "Hit 0 HP before finish in {:.0}% runs (avg finish {z_fin:.1})",
                    zero_hp_rate * 100.0
                ),
            });
        }

        let late_starts = samples.iter().filter(|s| s.is_late_start).count();
        let late_rate = late_starts as f64 / (total_runs as f64);
        if late_rate >= 0.25 {
            observations.push(DataObservationDto {
                badge: "LATE START".to_string(),
                severity: "warn".to_string(),
                text: format!(
                    "Delayed gate start (>= 80ms) in {:.0}% of runs",
                    late_rate * 100.0
                ),
            });
        }
    }

    // 4. Score Breakdown vs Teammates (fair 1v1: NO Ace x1.1 multiplier)
    let latest_lineup_json: Option<String> = conn
        .query_row(
            "SELECT lineup_json FROM lineup_epochs ORDER BY id DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .ok();
    let mut teammate_ids: Vec<(i64, u32, u8, bool)> = latest_lineup_json
        .and_then(|j| serde_json::from_str::<Vec<LineupSlotSnapshot>>(&j).ok())
        .map(|slots| {
            slots
                .into_iter()
                .filter(|s| s.distance_type == distance_type)
                .map(|s| (s.trained_chara_id, s.chara_id, s.running_style, s.is_ace))
                .collect()
        })
        .unwrap_or_default();

    if !teammate_ids.iter().any(|t| t.0 == trained_chara_id) {
        teammate_ids.push((trained_chara_id, chara_id, running_style, is_ace));
    }
    teammate_ids.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.0.cmp(&b.0)));

    let mut teammate_breakdown = Vec::with_capacity(teammate_ids.len());
    for (tid, cid, st, ace) in teammate_ids {
        let mut stmt = conn.prepare(
            "SELECT finish_order, base_score_placement, base_score_unique,
                    base_score_skills, base_score_positioning, flat_penalty_score
             FROM uma_race_entries
             WHERE trained_chara_id = ?1 AND distance_type = ?2 AND used_parfait = 0",
        )?;
        let rows: Vec<(u8, i64, i64, i64, i64, i64)> = stmt
            .query_map(params![tid, distance_type], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let cnt = rows.len() as u32;
        if cnt > 0 {
            let podium = rows.iter().filter(|r| r.0 <= 3).count() as f64 / (cnt as f64) * 100.0;
            let avg_pl = rows.iter().map(|r| r.1).sum::<i64>() / (cnt as i64);
            let avg_un = rows.iter().map(|r| r.2).sum::<i64>() / (cnt as i64);
            let avg_sk = rows.iter().map(|r| r.3).sum::<i64>() / (cnt as i64);
            let avg_po = rows.iter().map(|r| r.4).sum::<i64>() / (cnt as i64);
            let avg_pen = rows.iter().map(|r| r.5).sum::<i64>() / (cnt as i64);

            let placement = normalize_fair_score(avg_pl, opp_rate, latest_bonus);
            let unique_score = normalize_fair_score(avg_un, opp_rate, latest_bonus);
            let skills = normalize_fair_score(avg_sk, opp_rate, latest_bonus);
            let positioning = normalize_fair_score(avg_po, opp_rate, latest_bonus);
            let total = ((placement + unique_score + skills + positioning) as i64 + avg_pen)
                .max(0) as u32;
            let (t_name, _) = catalog.chara_name_and_color(cid);

            teammate_breakdown.push(TeammateScoreBreakdownDto {
                trained_chara_id: tid,
                name: t_name,
                running_style_label: running_style_label(st).to_string(),
                is_ace: ace,
                is_selected: tid == trained_chara_id,
                races_count: cnt,
                podium_rate: (podium * 10.0).round() / 10.0,
                placement,
                unique_score,
                skills,
                positioning,
                total,
            });
        }
    }

    let delta_vs_distance_avg = if !teammate_breakdown.is_empty() {
        let dist_mean = teammate_breakdown
            .iter()
            .map(|t| t.total as f64)
            .sum::<f64>()
            / (teammate_breakdown.len() as f64);
        let my_fair_total = teammate_breakdown
            .iter()
            .find(|t| t.is_selected)
            .map(|t| t.total as f64)
            .unwrap_or(mean_score);
        (my_fair_total - dist_mean).round() as i32
    } else {
        0
    };

    // 5. Current Build Skill Audit (scoped to this distance_type)
    let mut skill_audit = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT skill_id, SUM(procced) AS procs, COUNT(*) AS tot, AVG(trigger_phase) AS avg_ph
             FROM uma_skill_activations
             WHERE trained_chara_id = ?1 AND distance_type = ?2
             GROUP BY skill_id",
        )?;
        let rows = stmt.query_map(params![trained_chara_id, distance_type], |r| {
            Ok((
                r.get::<_, u32>(0)?,
                r.get::<_, u32>(1)?,
                r.get::<_, u32>(2)?,
                r.get::<_, Option<f64>>(3)?,
            ))
        })?;
        for row in rows {
            let (sid, procs, tot, avg_ph) = row?;
            let rate = if tot > 0 {
                (procs as f64 / tot as f64) * 100.0
            } else {
                0.0
            };
            let tier = if procs == 0 {
                "Dead"
            } else if rate >= 75.0 {
                "Reliable"
            } else if rate >= 40.0 {
                "Situational"
            } else {
                "Unreliable"
            };
            let phase_label = match avg_ph {
                None => "Never",
                Some(p) if p < 0.5 => "Early",
                Some(p) if p < 1.5 => "Mid",
                Some(_) => "Late",
            };
            let sk_meta = catalog.get_skill(sid);
            skill_audit.push(SkillAuditRowDto {
                skill_id: sid,
                icon_id: sk_meta.as_ref().map(|s| s.icon_id).unwrap_or(0),
                name: sk_meta
                    .as_ref()
                    .map(|s| s.name.clone())
                    .unwrap_or_else(|| format!("Skill #{sid}")),
                rarity: sk_meta
                    .as_ref()
                    .map(|s| s.rarity.clone())
                    .unwrap_or_else(|| "normal".to_string()),
                inherited: sk_meta.as_ref().is_some_and(|s| s.inherited),
                procced_count: procs,
                total_races: tot,
                proc_rate: (rate * 10.0).round() / 10.0,
                avg_trigger_phase: phase_label.to_string(),
                tier: tier.to_string(),
            });
        }
    }
    skill_audit.sort_by(|a, b| {
        rarity_rank(&a.rarity)
            .cmp(&rarity_rank(&b.rarity))
            .then_with(|| b.proc_rate.total_cmp(&a.proc_rate))
    });

    // 6. Archetype Skill Playbook (distance_type + running_style across all Umas)
    let style_filter_sql = match playbook_filter {
        PlaybookStyleFilter::All => "",
        PlaybookStyleFilter::SoloOnly => "AND same_style_count = 1",
        PlaybookStyleFilter::MultiStyleOnly => "AND same_style_count >= 2",
    };
    let mut archetype_playbook = Vec::new();
    {
        let sql = format!(
            "SELECT skill_id, SUM(procced) AS procs, COUNT(*) AS tot, COUNT(DISTINCT chara_id) AS umas
             FROM uma_skill_activations
             WHERE distance_type = ?1 AND running_style = ?2 {style_filter_sql}
             GROUP BY skill_id
             HAVING tot >= 1
             ORDER BY (CAST(procs AS REAL) / tot) DESC, tot DESC
             LIMIT 40"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![distance_type, running_style], |r| {
            Ok((
                r.get::<_, u32>(0)?,
                r.get::<_, u32>(1)?,
                r.get::<_, u32>(2)?,
                r.get::<_, u32>(3)?,
            ))
        })?;
        for row in rows {
            let (sid, procs, tot, umas) = row?;
            let rate = if tot > 0 {
                (procs as f64 / tot as f64) * 100.0
            } else {
                0.0
            };
            let sk_meta = catalog.get_skill(sid);
            archetype_playbook.push(ArchetypePlaybookRowDto {
                skill_id: sid,
                icon_id: sk_meta.as_ref().map(|s| s.icon_id).unwrap_or(0),
                name: sk_meta
                    .as_ref()
                    .map(|s| s.name.clone())
                    .unwrap_or_else(|| format!("Skill #{sid}")),
                rarity: sk_meta
                    .as_ref()
                    .map(|s| s.rarity.clone())
                    .unwrap_or_else(|| "normal".to_string()),
                proc_rate: (rate * 10.0).round() / 10.0,
                procced_count: procs,
                total_races: tot,
                distinct_umas_count: umas,
                currently_equipped: equipped_set.contains(&sid),
            });
        }
    }

    // 7. Snapshot History for (chara_id, distance_type)
    let mut snapshots = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT s.trained_chara_id, s.card_id, s.speed, s.stamina, s.power, s.guts, s.wiz,
                    s.first_seen_at, s.last_seen_at,
                    COUNT(e.id) AS races,
                    AVG(e.base_score_total) AS avg_base,
                    AVG(e.flat_penalty_score) AS avg_pen,
                    AVG(e.finish_order) AS avg_fin,
                    AVG(e.unique_procced) AS uniq_rate
             FROM trained_uma_snapshots s
             JOIN uma_race_entries e ON e.trained_chara_id = s.trained_chara_id
             WHERE s.chara_id = ?1 AND e.distance_type = ?2 AND e.used_parfait = 0
             GROUP BY s.trained_chara_id
             ORDER BY s.last_seen_at DESC",
        )?;
        let rows = stmt.query_map(params![chara_id, distance_type], |r| {
            let tid: i64 = r.get(0)?;
            let avg_base: f64 = r.get::<_, Option<f64>>(10)?.unwrap_or(0.0);
            let avg_pen: f64 = r.get::<_, Option<f64>>(11)?.unwrap_or(0.0);
            let avg_fin: f64 = r.get::<_, Option<f64>>(12)?.unwrap_or(0.0);
            let uniq_rate: f64 = r.get::<_, Option<f64>>(13)?.unwrap_or(0.0);
            Ok(UmaSnapshotRowDto {
                trained_chara_id: tid,
                card_id: r.get(1)?,
                speed: r.get(2)?,
                stamina: r.get(3)?,
                power: r.get(4)?,
                guts: r.get(5)?,
                wiz: r.get(6)?,
                first_seen_at: r.get(7)?,
                last_seen_at: r.get(8)?,
                races_count: r.get(9)?,
                avg_adjusted_score: normalize_fair_score_with_penalty(
                    avg_base.round() as i64,
                    avg_pen.round() as i64,
                    opp_rate,
                    latest_bonus,
                ),
                avg_finish: (avg_fin * 10.0).round() / 10.0,
                unique_proc_rate: (uniq_rate * 1000.0).round() / 10.0,
                is_current: tid == trained_chara_id,
            })
        })?;
        for row in rows {
            snapshots.push(row?);
        }
    }

    // 8. Default Snapshot Diff against best alternative snapshot with >=5 races (or any other)
    let compare_target = snapshots
        .iter()
        .filter(|s| s.trained_chara_id != trained_chara_id && s.races_count >= 5)
        .max_by_key(|s| s.avg_adjusted_score)
        .or_else(|| {
            snapshots
                .iter()
                .find(|s| s.trained_chara_id != trained_chara_id)
        });

    let default_diff = if let Some(other) = compare_target {
        compute_snapshot_diff(
            &conn,
            catalog,
            trained_chara_id,
            other.trained_chara_id,
            distance_type,
            opp_rate,
            latest_bonus,
        )
        .ok()
    } else {
        None
    };

    Ok(UmaDeepDiveDto {
        profile: UmaProfileDto {
            trained_chara_id,
            card_id,
            chara_id,
            name,
            color_main,
            distance_type,
            distance_label: distance_label(distance_type).to_string(),
            running_style,
            running_style_label: running_style_label(running_style).to_string(),
            is_ace,
            speed: spd,
            stamina: sta,
            power: pow,
            guts,
            wiz,
            aptitudes,
            races_count: total_runs,
            delta_vs_distance_avg,
        },
        consistency: ConsistencySummaryDto {
            p10_score: p10.round() as u32,
            mean_score: mean_score.round() as u32,
            p90_score: p90.round() as u32,
            swing_pct: (swing_pct * 10.0).round() / 10.0,
            avg_finish: (avg_finish * 10.0).round() / 10.0,
            podium_rate: (podium_rate * 10.0).round() / 10.0,
            unique_procced_avg,
            unique_missed_avg,
            unique_procced_count: procced_scores.len() as u32,
            unique_missed_count: missed_scores.len() as u32,
        },
        score_chart: ScoreChartDto {
            total_runs,
            recent_runs,
            histogram,
        },
        observations,
        teammate_breakdown,
        skill_audit,
        archetype_playbook,
        snapshots,
        default_diff,
    })
}

fn rarity_rank(rarity: &str) -> u8 {
    match rarity {
        "unique" => 0,
        "evolved" => 1,
        "rare" => 2,
        _ => 3,
    }
}

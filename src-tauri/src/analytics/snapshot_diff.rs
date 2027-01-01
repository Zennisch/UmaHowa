use std::collections::HashMap;

use rusqlite::{Connection, params};

use crate::catalog::CatalogStore;
use crate::db::models::EquippedSkill;
use crate::error::{AppError, AppResult};

use super::dto::{SkillDiffItemDto, SnapshotDiffDto, StatDeltasDto};
use super::stats::{normalize_fair_score, normalize_fair_score_with_penalty};

struct SnapshotStats {
    spd: u16,
    sta: u16,
    pow: u16,
    guts: u16,
    wiz: u16,
    skill_count: u32,
    races: u32,
    unique_rate: f64,
    avg_score: i32,
    avg_unique: i32,
    style_comp: String,
    /// `skill_id -> (rate_pct, procced_count, total_races)`
    skill_rates: HashMap<u32, (f64, u32, u32)>,
}

fn load_snapshot_stats(
    conn: &Connection,
    trained_chara_id: i64,
    distance_type: u8,
    opp_rate: f64,
    latest_bonus: i64,
) -> AppResult<SnapshotStats> {
    let (spd, sta, pow, guts, wiz, eq_json) = conn
        .query_row(
            "SELECT speed, stamina, power, guts, wiz, equipped_skills_json
             FROM trained_uma_snapshots WHERE trained_chara_id = ?1",
            params![trained_chara_id],
            |r| {
                Ok((
                    r.get::<_, u16>(0)?,
                    r.get::<_, u16>(1)?,
                    r.get::<_, u16>(2)?,
                    r.get::<_, u16>(3)?,
                    r.get::<_, u16>(4)?,
                    r.get::<_, String>(5)?,
                ))
            },
        )
        .map_err(|e| AppError::Ingest(format!("Snapshot {trained_chara_id} not found: {e}")))?;

    let equipped: Vec<EquippedSkill> = serde_json::from_str(&eq_json).unwrap_or_default();

    let (races, avg_base, avg_pen, avg_uniq, uniq_rate): (u32, f64, f64, f64, f64) = conn.query_row(
        "SELECT COUNT(*),
                COALESCE(AVG(base_score_total), 0),
                COALESCE(AVG(flat_penalty_score), 0),
                COALESCE(AVG(base_score_unique), 0),
                COALESCE(AVG(unique_procced), 0)
         FROM uma_race_entries
         WHERE trained_chara_id = ?1 AND distance_type = ?2 AND used_parfait = 0",
        params![trained_chara_id, distance_type],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
    )?;

    let style_comp: String = conn
        .query_row(
            "SELECT r.style_comp_tag
             FROM uma_race_entries e
             JOIN match_rounds r ON r.id = e.round_id
             WHERE e.trained_chara_id = ?1 AND e.distance_type = ?2
             GROUP BY r.style_comp_tag
             ORDER BY COUNT(*) DESC
             LIMIT 1",
            params![trained_chara_id, distance_type],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "N/A".to_string());

    let mut skill_rates = HashMap::new();
    let mut stmt = conn.prepare(
        "SELECT skill_id, SUM(procced), COUNT(*)
         FROM uma_skill_activations
         WHERE trained_chara_id = ?1 AND distance_type = ?2
         GROUP BY skill_id",
    )?;
    let rows = stmt.query_map(params![trained_chara_id, distance_type], |r| {
        Ok((
            r.get::<_, u32>(0)?,
            r.get::<_, u32>(1)?,
            r.get::<_, u32>(2)?,
        ))
    })?;
    for row in rows {
        let (sid, procs, tot) = row?;
        let rate = if tot > 0 {
            (procs as f64 / tot as f64) * 100.0
        } else {
            0.0
        };
        skill_rates.insert(sid, (rate, procs, tot));
    }

    Ok(SnapshotStats {
        spd,
        sta,
        pow,
        guts,
        wiz,
        skill_count: equipped.len() as u32,
        races,
        unique_rate: (uniq_rate * 1000.0).round() / 10.0,
        avg_score: normalize_fair_score_with_penalty(
            avg_base.round() as i64,
            avg_pen.round() as i64,
            opp_rate,
            latest_bonus,
        ) as i32,
        avg_unique: normalize_fair_score(avg_uniq.round() as i64, opp_rate, latest_bonus) as i32,
        style_comp,
        skill_rates,
    })
}

pub fn compute_snapshot_diff(
    conn: &Connection,
    catalog: &CatalogStore,
    base_id: i64,
    target_id: i64,
    distance_type: u8,
    opp_rate: f64,
    latest_bonus: i64,
) -> AppResult<SnapshotDiffDto> {
    let base = load_snapshot_stats(conn, base_id, distance_type, opp_rate, latest_bonus)?;
    let target = load_snapshot_stats(conn, target_id, distance_type, opp_rate, latest_bonus)?;

    let mut dropped_reliable_skills = Vec::new();
    for (&sid, &(rate, procs, tot)) in &target.skill_rates {
        if !base.skill_rates.contains_key(&sid) && rate >= 60.0 {
            let meta = catalog.get_skill(sid);
            dropped_reliable_skills.push(SkillDiffItemDto {
                skill_id: sid,
                name: meta
                    .as_ref()
                    .map(|s| s.name.clone())
                    .unwrap_or_else(|| format!("Skill #{sid}")),
                rarity: meta
                    .as_ref()
                    .map(|s| s.rarity.clone())
                    .unwrap_or_else(|| "normal".to_string()),
                proc_rate: (rate * 10.0).round() / 10.0,
                procced_count: procs,
                total_races: tot,
                cost: meta.and_then(|s| s.cost),
            });
        }
    }
    dropped_reliable_skills.sort_by(|a, b| b.proc_rate.total_cmp(&a.proc_rate));

    let mut added_low_proc_skills = Vec::new();
    for (&sid, &(rate, procs, tot)) in &base.skill_rates {
        if !target.skill_rates.contains_key(&sid) && rate < 15.0 {
            let meta = catalog.get_skill(sid);
            added_low_proc_skills.push(SkillDiffItemDto {
                skill_id: sid,
                name: meta
                    .as_ref()
                    .map(|s| s.name.clone())
                    .unwrap_or_else(|| format!("Skill #{sid}")),
                rarity: meta
                    .as_ref()
                    .map(|s| s.rarity.clone())
                    .unwrap_or_else(|| "normal".to_string()),
                proc_rate: (rate * 10.0).round() / 10.0,
                procced_count: procs,
                total_races: tot,
                cost: meta.and_then(|s| s.cost),
            });
        }
    }
    added_low_proc_skills.sort_by(|a, b| a.proc_rate.total_cmp(&b.proc_rate));

    Ok(SnapshotDiffDto {
        base_id,
        target_id,
        base_stats: vec![base.spd, base.sta, base.pow, base.guts, base.wiz],
        target_stats: vec![target.spd, target.sta, target.pow, target.guts, target.wiz],
        stat_deltas: StatDeltasDto {
            d_spd: base.spd as i32 - target.spd as i32,
            d_sta: base.sta as i32 - target.sta as i32,
            d_pow: base.pow as i32 - target.pow as i32,
            d_guts: base.guts as i32 - target.guts as i32,
            d_wiz: base.wiz as i32 - target.wiz as i32,
        },
        base_skill_count: base.skill_count,
        target_skill_count: target.skill_count,
        base_unique_rate: base.unique_rate,
        target_unique_rate: target.unique_rate,
        base_races: base.races,
        target_races: target.races,
        d_avg_score: base.avg_score - target.avg_score,
        d_unique_score: base.avg_unique - target.avg_unique,
        d_skill_count: base.skill_count as i32 - target.skill_count as i32,
        base_style_comp: base.style_comp,
        target_style_comp: target.style_comp,
        dropped_reliable_skills,
        added_low_proc_skills,
    })
}

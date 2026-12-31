use std::collections::HashMap;

use rusqlite::{Connection, params};

use crate::catalog::CatalogStore;
use crate::db::models::EquippedSkill;
use crate::error::{AppError, AppResult};

use super::dto::{SkillDiffItemDto, SnapshotDiffDto, StatDeltasDto};
use super::stats::normalize_score;

struct SnapshotStats {
    spd: i32,
    sta: i32,
    pow: i32,
    guts: i32,
    wiz: i32,
    skill_count: i32,
    avg_score: i32,
    avg_unique: i32,
    style_comp: String,
    skill_rates: HashMap<u32, f64>,
}

fn load_snapshot_stats(
    conn: &Connection,
    trained_chara_id: i64,
    distance_type: u8,
    latest_bonus: i64,
) -> AppResult<SnapshotStats> {
    let (spd, sta, pow, guts, wiz, eq_json) = conn
        .query_row(
            "SELECT speed, stamina, power, guts, wiz, equipped_skills_json
             FROM trained_uma_snapshots WHERE trained_chara_id = ?1",
            params![trained_chara_id],
            |r| {
                Ok((
                    r.get::<_, i32>(0)?,
                    r.get::<_, i32>(1)?,
                    r.get::<_, i32>(2)?,
                    r.get::<_, i32>(3)?,
                    r.get::<_, i32>(4)?,
                    r.get::<_, String>(5)?,
                ))
            },
        )
        .map_err(|e| AppError::Ingest(format!("Snapshot {trained_chara_id} not found: {e}")))?;

    let equipped: Vec<EquippedSkill> = serde_json::from_str(&eq_json).unwrap_or_default();

    let (avg_base, avg_uniq): (f64, f64) = conn.query_row(
        "SELECT COALESCE(AVG(base_score_total * CASE WHEN is_ace = 1 THEN 1.1 ELSE 1.0 END), 0),
                COALESCE(AVG(base_score_unique), 0)
         FROM uma_race_entries
         WHERE trained_chara_id = ?1 AND distance_type = ?2 AND used_parfait = 0",
        params![trained_chara_id, distance_type],
        |r| Ok((r.get(0)?, r.get(1)?)),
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
        "SELECT skill_id, CAST(SUM(procced) AS REAL) / COUNT(*)
         FROM uma_skill_activations
         WHERE trained_chara_id = ?1 AND distance_type = ?2
         GROUP BY skill_id",
    )?;
    let rows = stmt.query_map(params![trained_chara_id, distance_type], |r| {
        Ok((r.get::<_, u32>(0)?, r.get::<_, f64>(1)?))
    })?;
    for row in rows {
        let (sid, rate) = row?;
        skill_rates.insert(sid, rate * 100.0);
    }

    Ok(SnapshotStats {
        spd,
        sta,
        pow,
        guts,
        wiz,
        skill_count: equipped.len() as i32,
        avg_score: normalize_score(avg_base.round() as i64, latest_bonus, 1.0) as i32,
        avg_unique: normalize_score(avg_uniq.round() as i64, latest_bonus, 1.0) as i32,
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
    latest_bonus: i64,
) -> AppResult<SnapshotDiffDto> {
    let base = load_snapshot_stats(conn, base_id, distance_type, latest_bonus)?;
    let target = load_snapshot_stats(conn, target_id, distance_type, latest_bonus)?;

    let mut dropped_reliable_skills = Vec::new();
    for (&sid, &rate) in &target.skill_rates {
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
            });
        }
    }
    dropped_reliable_skills.sort_by(|a, b| b.proc_rate.total_cmp(&a.proc_rate));

    let mut added_low_proc_skills = Vec::new();
    for (&sid, &rate) in &base.skill_rates {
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
            });
        }
    }
    added_low_proc_skills.sort_by(|a, b| a.proc_rate.total_cmp(&b.proc_rate));

    Ok(SnapshotDiffDto {
        base_id,
        target_id,
        stat_deltas: StatDeltasDto {
            d_spd: base.spd - target.spd,
            d_sta: base.sta - target.sta,
            d_pow: base.pow - target.pow,
            d_guts: base.guts - target.guts,
            d_wiz: base.wiz - target.wiz,
        },
        d_avg_score: base.avg_score - target.avg_score,
        d_unique_score: base.avg_unique - target.avg_unique,
        d_skill_count: base.skill_count - target.skill_count,
        base_style_comp: base.style_comp,
        target_style_comp: target.style_comp,
        dropped_reliable_skills,
        added_low_proc_skills,
    })
}

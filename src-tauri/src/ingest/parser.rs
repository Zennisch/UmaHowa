use std::collections::HashMap;
use std::path::Path;
use std::time::UNIX_EPOCH;

use chrono::NaiveDateTime;
use rusqlite::{OptionalExtension, Transaction, params};
use sha2::{Digest, Sha256};

use crate::db::Database;
use crate::db::models::{EquippedSkill, FactorEntry, LineupSlotSnapshot, SupportCardSlot};
use crate::error::{AppError, AppResult};

use super::race_scenario::decode_race_scenario;
use super::raw::{
    RawRaceResult, RawRaceStartParam, RawScoreEntry, RawTeamTrialFile, RawTrainedCharaCopy,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IngestOutcome {
    Ingested { match_id: i64 },
    Duplicate,
    SkippedAlreadyScanned,
    Invalid(String),
}

fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// Parses `TT-YYYYMMDD_HHMMSS_mmm.json` into Unix seconds, falling back to file mtime.
pub fn parse_captured_at(filename: &str, fallback_mtime: i64) -> i64 {
    let stem = filename
        .strip_prefix("TT-")
        .and_then(|s| s.strip_suffix(".json"));
    if let Some(stem) = stem
        && stem.len() >= 15
        && let Ok(dt) = NaiveDateTime::parse_from_str(&stem[..15], "%Y%m%d_%H%M%S")
    {
        return dt.and_utc().timestamp();
    }
    fallback_mtime
}

fn calc_base_score(entry: &RawScoreEntry) -> i64 {
    let bonus_sum: i64 = entry.bonus_array.iter().map(|b| b.bonus_score).sum();
    (entry.score - bonus_sum).max(0)
}

fn style_code(running_style: u8) -> &'static str {
    match running_style {
        1 => "F",
        2 => "P",
        3 => "L",
        4 => "E",
        _ => "?",
    }
}

fn build_style_comp_tag(styles: &[u8]) -> String {
    let mut counts = [0u8; 5];
    for &st in styles {
        if (1..=4).contains(&st) {
            counts[st as usize] += 1;
        }
    }
    let mut parts = Vec::new();
    for st in 1..=4u8 {
        if counts[st as usize] > 0 {
            parts.push(format!("{}{}", counts[st as usize], style_code(st)));
        }
    }
    parts.join("-")
}

fn compute_match_fingerprint(pairs: &[(&RawRaceStartParam, &RawRaceResult)]) -> String {
    let mut parts: Vec<String> = pairs
        .iter()
        .map(|(sp, rr)| {
            format!(
                "{}:{}:{}:{}",
                sp.round, sp.race_instance_id, sp.random_seed, rr.team_total_score
            )
        })
        .collect();
    parts.sort();
    sha256_hex(&parts.join("|"))
}

fn compute_lineup_hash(slots: &[LineupSlotSnapshot]) -> (String, String) {
    let mut sorted = slots.to_vec();
    sorted.sort_by(|a, b| {
        a.distance_type
            .cmp(&b.distance_type)
            .then_with(|| b.is_ace.cmp(&a.is_ace))
            .then_with(|| a.trained_chara_id.cmp(&b.trained_chara_id))
    });
    let canonical: String = sorted
        .iter()
        .map(|s| {
            format!(
                "{}:{}:{}:{}",
                s.distance_type,
                s.trained_chara_id,
                s.running_style,
                u8::from(s.is_ace)
            )
        })
        .collect::<Vec<_>>()
        .join("|");
    let json = serde_json::to_string(&sorted).unwrap_or_else(|_| "[]".to_string());
    (sha256_hex(&canonical), json)
}

/// Ingests a single `TT-*.json` file atomically into SQLite.
pub fn ingest_tt_file(db: &Database, path: &Path) -> AppResult<IngestOutcome> {
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| AppError::Ingest("Invalid filename".into()))?
        .to_string();

    let meta = std::fs::metadata(path)?;
    let file_size = meta.len() as i64;
    let mtime_unix = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    {
        let conn = db.conn()?;
        let already: Option<(i64, i64)> = conn
            .query_row(
                "SELECT file_size, mtime_unix FROM ingested_files WHERE filename = ?1",
                params![&filename],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((sz, mt)) = already
            && sz == file_size
            && mt == mtime_unix
        {
            return Ok(IngestOutcome::SkippedAlreadyScanned);
        }
    }

    let bytes = std::fs::read(path)?;
    let now_unix = chrono::Utc::now().timestamp();
    let captured_at = parse_captured_at(&filename, mtime_unix);

    let parsed_raw: RawTeamTrialFile = match serde_json::from_slice(&bytes) {
        Ok(v) => v,
        Err(err) => {
            let mut conn = db.conn()?;
            let tx = conn.transaction()?;
            record_ingested_file(&tx, &filename, file_size, mtime_unix, "invalid", now_unix)?;
            tx.commit()?;
            return Ok(IngestOutcome::Invalid(format!("JSON parse failed: {err}")));
        }
    };

    if parsed_raw.race_start_params_array.len() != 5 || parsed_raw.race_result_array.len() != 5 {
        let mut conn = db.conn()?;
        let tx = conn.transaction()?;
        record_ingested_file(&tx, &filename, file_size, mtime_unix, "invalid", now_unix)?;
        tx.commit()?;
        return Ok(IngestOutcome::Invalid(
            "Expected 5 rounds in Team Trials file".into(),
        ));
    }

    let mut start_by_round: HashMap<u8, &RawRaceStartParam> = HashMap::new();
    for sp in &parsed_raw.race_start_params_array {
        start_by_round.insert(sp.round, sp);
    }
    let mut pairs: Vec<(&RawRaceStartParam, &RawRaceResult)> = Vec::with_capacity(5);
    for rr in &parsed_raw.race_result_array {
        if let Some(&sp) = start_by_round.get(&rr.round) {
            pairs.push((sp, rr));
        }
    }
    pairs.sort_by_key(|(sp, _)| sp.round);
    if pairs.len() != 5 {
        return Ok(IngestOutcome::Invalid(
            "Mismatched rounds between params and results".into(),
        ));
    }

    let fingerprint = compute_match_fingerprint(&pairs);
    let mut conn = db.conn()?;
    let tx = conn.transaction()?;

    let existing_match: Option<i64> = tx
        .query_row(
            "SELECT id FROM matches WHERE match_fingerprint = ?1",
            params![&fingerprint],
            |r| r.get(0),
        )
        .optional()?;
    if existing_match.is_some() {
        record_ingested_file(&tx, &filename, file_size, mtime_unix, "duplicate", now_unix)?;
        tx.commit()?;
        return Ok(IngestOutcome::Duplicate);
    }

    let extra_copy_by_id: HashMap<i64, &RawTrainedCharaCopy> = parsed_raw
        .user_trained_chara_array_copy
        .iter()
        .map(|c| (c.trained_chara_id, c))
        .collect();

    let used_parfait = !parsed_raw.use_item_id_array.is_empty();
    let support_bonus = parsed_raw.support_card_bonus;
    let support_mult = 1.0 + (support_bonus as f64) / 10000.0;

    // Decode all 5 rounds first before inserting
    let mut lineup_slots: Vec<LineupSlotSnapshot> = Vec::with_capacity(15);
    let mut decoded_rounds = Vec::with_capacity(5);

    for (sp, rr) in &pairs {
        let scenario = if !rr.race_scenario.is_empty() {
            Some(decode_race_scenario(&rr.race_scenario)?)
        } else {
            None
        };

        let player_horses: Vec<_> = sp
            .race_horse_data_array
            .iter()
            .filter(|h| h.team_id == 1)
            .collect();
        for ph in &player_horses {
            lineup_slots.push(LineupSlotSnapshot {
                distance_type: rr.distance_type,
                trained_chara_id: ph.trained_chara_id,
                chara_id: ph.chara_id,
                card_id: ph.card_id,
                running_style: ph.running_style,
                is_ace: ph.team_member_id == 1,
            });
        }
        decoded_rounds.push((*sp, *rr, scenario));
    }

    let (lineup_hash, lineup_json) = compute_lineup_hash(&lineup_slots);
    let lineup_epoch_id = upsert_lineup_epoch(&tx, &lineup_hash, &lineup_json, captured_at)?;

    // Insert placeholder match row, update totals after rounds
    tx.execute(
        "INSERT INTO matches (
            match_fingerprint, source_filename, captured_at, lineup_epoch_id,
            raw_total_score, base_total_score, adj_total_score, used_parfait, support_card_bonus
        ) VALUES (?1, ?2, ?3, ?4, 0, 0, 0, ?5, ?6)",
        params![
            &fingerprint,
            &filename,
            captured_at,
            lineup_epoch_id,
            i64::from(used_parfait),
            support_bonus
        ],
    )?;
    let match_id = tx.last_insert_rowid();

    let mut match_raw_total: i64 = 0;
    let mut match_base_total: i64 = 0;
    let mut match_adj_total: i64 = 0;

    for (sp, rr, scenario_opt) in decoded_rounds {
        let player_horses: Vec<_> = sp
            .race_horse_data_array
            .iter()
            .filter(|h| h.team_id == 1)
            .collect();
        let styles: Vec<u8> = player_horses.iter().map(|h| h.running_style).collect();
        let style_comp_tag = build_style_comp_tag(&styles);

        let base_team_bonus: i64 = rr.team_score_array.iter().map(calc_base_score).sum();
        let adj_team_bonus = ((base_team_bonus as f64) * support_mult).round() as i64;

        let course_length_m = scenario_opt
            .as_ref()
            .map(|s| s.course_length_m as i64)
            .unwrap_or(0);

        tx.execute(
            "INSERT INTO match_rounds (
                match_id, round_num, distance_type, race_instance_id, course_length_m,
                season, weather, ground_condition, self_evaluate, opponent_evaluate,
                win_type, consecutive_wins, raw_round_score, base_team_bonus, adj_round_score, style_comp_tag
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, 0, ?15)",
            params![
                match_id,
                rr.round,
                rr.distance_type,
                sp.race_instance_id,
                course_length_m,
                sp.season,
                sp.weather,
                sp.ground_condition,
                sp.self_evaluate,
                sp.opponent_evaluate,
                rr.win_type,
                rr.current_consecutive_win_count,
                rr.team_total_score,
                base_team_bonus,
                &style_comp_tag
            ],
        )?;
        let round_id = tx.last_insert_rowid();

        let result_by_id: HashMap<i64, _> = rr
            .chara_result_array
            .iter()
            .filter(|c| c.team_id == 1)
            .map(|c| (c.trained_chara_id, c))
            .collect();

        let mut round_base_sum = base_team_bonus;
        let mut round_adj_sum = adj_team_bonus;

        for ph in player_horses {
            let same_style_count = styles.iter().filter(|&&s| s == ph.running_style).count() as u8;
            let is_ace = ph.team_member_id == 1;

            upsert_trained_uma_snapshot(
                &tx,
                ph,
                extra_copy_by_id.get(&ph.trained_chara_id).copied(),
                captured_at,
            )?;

            let cr = result_by_id.get(&ph.trained_chara_id).ok_or_else(|| {
                AppError::Ingest(format!(
                    "Missing chara_result for trained_chara_id={}",
                    ph.trained_chara_id
                ))
            })?;

            let mut raw_score_total: i64 = 0;
            let mut flat_penalty_score: i64 = 0;
            let mut base_placement: i64 = 0;
            let mut base_unique: i64 = 0;
            let mut base_skills: i64 = 0;
            let mut base_positioning: i64 = 0;
            let mut rare_procced: u32 = 0;
            let mut normal_procced: u32 = 0;
            let mut unique_procced_from_score = false;

            for se in &cr.score_array {
                raw_score_total += se.score;
                if se.score < 0 && se.bonus_array.is_empty() {
                    flat_penalty_score += se.score;
                    continue;
                }
                let base = calc_base_score(se);
                match se.raw_score_id {
                    60..=71 => base_placement += base,
                    41 | 42 | 50 | 51 | 52 => {
                        base_unique += base;
                        if se.num > 0 || base > 0 {
                            unique_procced_from_score = true;
                        }
                    }
                    56 => {
                        base_skills += base;
                        rare_procced += se.num.max(1);
                    }
                    57 => {
                        base_skills += base;
                        normal_procced += se.num.max(1);
                    }
                    _ => base_positioning += base,
                }
            }

            let base_total = base_placement + base_unique + base_skills + base_positioning;
            let adj_total =
                (((base_total as f64) * support_mult).round() as i64 + flat_penalty_score).max(0);

            round_base_sum += base_total;
            round_adj_sum += adj_total;

            let horse_idx = (ph.frame_order.saturating_sub(1)) as usize;
            let h_scen = scenario_opt.as_ref().and_then(|s| s.horses.get(horse_idx));

            let finish_time_ms = h_scen
                .map(|h| h.finish_time_ms as i64)
                .unwrap_or_else(|| (cr.finish_time / 10).max(0));

            let unique_procced = unique_procced_from_score
                || h_scen.is_some_and(|h| {
                    h.skill_procs
                        .keys()
                        .any(|&sid| (100000..=199999).contains(&sid))
                });

            tx.execute(
                "INSERT INTO uma_race_entries (
                    round_id, match_id, captured_at, used_parfait, distance_type,
                    trained_chara_id, chara_id, running_style, same_style_count, is_ace,
                    motivation, frame_order, finish_order, finish_time_ms,
                    mid_race_order, late_entry_order, finish_hp, hit_zero_hp,
                    start_delay_ms, is_late_start, rushed_ms, had_duel,
                    unique_procced, rare_skills_procced, normal_skills_procced,
                    raw_score_total, base_score_placement, base_score_unique,
                    base_score_skills, base_score_positioning, base_score_total, adj_score_total,
                    flat_penalty_score
                ) VALUES (
                    ?1, ?2, ?3, ?4, ?5,
                    ?6, ?7, ?8, ?9, ?10,
                    ?11, ?12, ?13, ?14,
                    ?15, ?16, ?17, ?18,
                    ?19, ?20, ?21, ?22,
                    ?23, ?24, ?25,
                    ?26, ?27, ?28,
                    ?29, ?30, ?31, ?32,
                    ?33
                )",
                params![
                    round_id,
                    match_id,
                    captured_at,
                    i64::from(used_parfait),
                    rr.distance_type,
                    ph.trained_chara_id,
                    ph.chara_id,
                    ph.running_style,
                    same_style_count,
                    i64::from(is_ace),
                    ph.motivation,
                    ph.frame_order,
                    cr.finish_order,
                    finish_time_ms,
                    h_scen.and_then(|h| h.mid_race_order.map(i64::from)),
                    h_scen.and_then(|h| h.late_entry_order.map(i64::from)),
                    h_scen.and_then(|h| h.finish_hp.map(i64::from)),
                    i64::from(h_scen.is_some_and(|h| h.hit_zero_hp)),
                    h_scen.map(|h| h.start_delay_ms as i64).unwrap_or(0),
                    i64::from(h_scen.is_some_and(|h| h.is_late_start)),
                    h_scen.map(|h| h.rushed_ms as i64).unwrap_or(0),
                    i64::from(h_scen.is_some_and(|h| h.had_duel)),
                    i64::from(unique_procced),
                    rare_procced,
                    normal_procced,
                    raw_score_total,
                    base_placement,
                    base_unique,
                    base_skills,
                    base_positioning,
                    base_total,
                    adj_total,
                    flat_penalty_score
                ],
            )?;
            let entry_id = tx.last_insert_rowid();

            // Record every equipped skill (procced=0 and procced=1) plus any proc from scenario
            let mut recorded_skills: HashMap<u32, (u8, Option<u8>, u8)> = HashMap::new();
            for sk in &ph.skill_array {
                recorded_skills.insert(sk.skill_id, (0, None, 0));
            }
            if let Some(hs) = h_scen {
                for (&sid, &(phase, count)) in &hs.skill_procs {
                    recorded_skills.insert(sid, (1, Some(phase), count));
                }
            }

            let mut stmt = tx.prepare_cached(
                "INSERT OR REPLACE INTO uma_skill_activations (
                    entry_id, distance_type, running_style, same_style_count,
                    trained_chara_id, chara_id, skill_id, procced, trigger_phase, activation_count
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )?;
            for (sid, (procced, phase, count)) in recorded_skills {
                stmt.execute(params![
                    entry_id,
                    rr.distance_type,
                    ph.running_style,
                    same_style_count,
                    ph.trained_chara_id,
                    ph.chara_id,
                    sid,
                    procced,
                    phase,
                    count
                ])?;
            }
        }

        tx.execute(
            "UPDATE match_rounds SET adj_round_score = ?1 WHERE id = ?2",
            params![round_adj_sum, round_id],
        )?;

        match_raw_total += rr.team_total_score;
        match_base_total += round_base_sum;
        match_adj_total += round_adj_sum;
    }

    tx.execute(
        "UPDATE matches SET raw_total_score = ?1, base_total_score = ?2, adj_total_score = ?3 WHERE id = ?4",
        params![match_raw_total, match_base_total, match_adj_total, match_id],
    )?;

    if let Some(rp) = &parsed_raw.rp_info {
        tx.execute(
            "INSERT INTO account_stamina_state (id, current_rp, max_rp, rp_full_at, updated_at)
             VALUES (1, ?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
               current_rp = CASE WHEN excluded.updated_at >= account_stamina_state.updated_at THEN excluded.current_rp ELSE account_stamina_state.current_rp END,
               max_rp = CASE WHEN excluded.updated_at >= account_stamina_state.updated_at THEN excluded.max_rp ELSE account_stamina_state.max_rp END,
               rp_full_at = CASE WHEN excluded.updated_at >= account_stamina_state.updated_at THEN excluded.rp_full_at ELSE account_stamina_state.rp_full_at END,
               updated_at = MAX(account_stamina_state.updated_at, excluded.updated_at)",
            params![rp.current_rp, rp.max_rp, rp.max_recovery_time, captured_at],
        )?;
    }

    record_ingested_file(&tx, &filename, file_size, mtime_unix, "ok", now_unix)?;
    tx.commit()?;

    Ok(IngestOutcome::Ingested { match_id })
}

fn upsert_lineup_epoch(
    tx: &Transaction<'_>,
    lineup_hash: &str,
    lineup_json: &str,
    captured_at: i64,
) -> AppResult<i64> {
    let latest: Option<(i64, String, i64, i64)> = tx
        .query_row(
            "SELECT id, lineup_hash, first_match_at, last_match_at FROM lineup_epochs ORDER BY id DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;

    if let Some((epoch_id, prev_hash, first_at, last_at)) = latest
        && prev_hash == lineup_hash
    {
        tx.execute(
            "UPDATE lineup_epochs
             SET first_match_at = ?1, last_match_at = ?2, matches_count = matches_count + 1
             WHERE id = ?3",
            params![
                first_at.min(captured_at),
                last_at.max(captured_at),
                epoch_id
            ],
        )?;
        return Ok(epoch_id);
    }

    tx.execute(
        "INSERT INTO lineup_epochs (lineup_hash, lineup_json, first_match_at, last_match_at, matches_count)
         VALUES (?1, ?2, ?3, ?3, 1)",
        params![lineup_hash, lineup_json, captured_at],
    )?;
    Ok(tx.last_insert_rowid())
}

fn upsert_trained_uma_snapshot(
    tx: &Transaction<'_>,
    ph: &super::raw::RawRaceHorseData,
    copy_opt: Option<&RawTrainedCharaCopy>,
    captured_at: i64,
) -> AppResult<()> {
    let aptitudes = [
        ph.proper_ground_turf,
        ph.proper_ground_dirt,
        ph.proper_distance_short,
        ph.proper_distance_mile,
        ph.proper_distance_middle,
        ph.proper_distance_long,
        ph.proper_running_style_nige,
        ph.proper_running_style_senko,
        ph.proper_running_style_sashi,
        ph.proper_running_style_oikomi,
    ];
    let aptitudes_json = serde_json::to_string(&aptitudes)?;

    let equipped_skills: Vec<EquippedSkill> = ph
        .skill_array
        .iter()
        .map(|s| EquippedSkill {
            id: s.skill_id,
            lv: s.level,
        })
        .collect();
    let equipped_skills_json = serde_json::to_string(&equipped_skills)?;

    let support_cards: Vec<SupportCardSlot> = copy_opt
        .map(|c| {
            c.support_card_array
                .iter()
                .map(|s| SupportCardSlot {
                    pos: s.position,
                    id: s.support_card_id,
                    lb: s.limit_break_count,
                })
                .collect()
        })
        .unwrap_or_default();
    let support_cards_json = serde_json::to_string(&support_cards)?;

    let factors: Vec<FactorEntry> = copy_opt
        .map(|c| {
            c.factor_info_array
                .iter()
                .map(|f| FactorEntry {
                    id: f.factor_id,
                    lv: f.level,
                })
                .collect()
        })
        .unwrap_or_default();
    let factors_json = serde_json::to_string(&factors)?;

    let rank_score = copy_opt.map(|c| c.rank_score).unwrap_or(0);
    let scenario_id = copy_opt.map(|c| c.scenario_id).unwrap_or(0);
    let created_in_game_at = copy_opt.and_then(|c| c.create_time.clone());

    tx.execute(
        "INSERT INTO trained_uma_snapshots (
            trained_chara_id, card_id, chara_id, speed, stamina, power, guts, wiz,
            rank_score, rarity, talent_level, scenario_id, created_in_game_at,
            aptitudes_json, equipped_skills_json, support_cards_json, factors_json,
            first_seen_at, last_seen_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?18)
        ON CONFLICT(trained_chara_id) DO UPDATE SET
            first_seen_at = MIN(trained_uma_snapshots.first_seen_at, excluded.first_seen_at),
            last_seen_at  = MAX(trained_uma_snapshots.last_seen_at, excluded.last_seen_at),
            rank_score    = CASE WHEN excluded.rank_score > 0 THEN excluded.rank_score ELSE trained_uma_snapshots.rank_score END",
        params![
            ph.trained_chara_id,
            ph.card_id,
            ph.chara_id,
            ph.speed,
            ph.stamina,
            ph.pow,
            ph.guts,
            ph.wiz,
            rank_score,
            ph.rarity,
            ph.talent_level,
            scenario_id,
            created_in_game_at,
            aptitudes_json,
            equipped_skills_json,
            support_cards_json,
            factors_json,
            captured_at,
        ],
    )?;

    Ok(())
}

fn record_ingested_file(
    tx: &Transaction<'_>,
    filename: &str,
    file_size: i64,
    mtime_unix: i64,
    status: &str,
    ingested_at: i64,
) -> AppResult<()> {
    tx.execute(
        "INSERT OR REPLACE INTO ingested_files (filename, file_size, mtime_unix, status, ingested_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![filename, file_size, mtime_unix, status, ingested_at],
    )?;
    Ok(())
}

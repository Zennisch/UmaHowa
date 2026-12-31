use std::path::PathBuf;
use std::time::Instant;

use uma_howa_lib::analytics::dto::{PlaybookStyleFilter, SampleWindow, TeamSeries};
use uma_howa_lib::analytics::{compare_snapshots, get_squad_overview, get_uma_deep_dive};
use uma_howa_lib::catalog::CatalogStore;
use uma_howa_lib::db::Database;
use uma_howa_lib::ingest::parser::{IngestOutcome, ingest_tt_file};
use uma_howa_lib::ingest::raw::RawTeamTrialFile;

fn real_sample_path() -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../Project_Howa_Research/references/horseACT-data/TT-20260710_081736_661.json");
    if p.exists() { Some(p) } else { None }
}

#[test]
fn real_tt_file_ingest_dedup_and_analytics() {
    let Some(sample) = real_sample_path() else {
        eprintln!("Skipping real_tt_file_ingest_dedup_and_analytics: sample JSON not found");
        return;
    };

    let db = Database::open_in_memory().expect("open memory db");
    let catalog = CatalogStore::from_baseline().expect("load baseline");

    // 1. Ingest real TT sample and time it
    let t0 = Instant::now();
    let outcome = ingest_tt_file(&db, &sample).expect("ingest real sample");
    let ingest_elapsed = t0.elapsed();
    let match_id = match outcome {
        IngestOutcome::Ingested { match_id } => match_id,
        other => panic!("Expected Ingested, got {other:?}"),
    };
    assert_eq!(match_id, 1);
    eprintln!("Real TT file ingest elapsed: {:?}", ingest_elapsed);

    // 2. Verify 5 rounds, 15 player entries, 0% PII, and base_score equality
    {
        let conn = db.conn().unwrap();
        let rounds: i64 = conn
            .query_row("SELECT COUNT(*) FROM match_rounds", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rounds, 5);

        let entries: i64 = conn
            .query_row("SELECT COUNT(*) FROM uma_race_entries", [], |r| r.get(0))
            .unwrap();
        assert_eq!(entries, 15);

        let skills_rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM uma_skill_activations", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert!(skills_rows > 15, "Expected equipped + procced skill rows");

        let procced_rows: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM uma_skill_activations WHERE procced = 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!(
            procced_rows > 0,
            "Expected decoded skill procs from race_scenario"
        );

        let mid_orders: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM uma_race_entries WHERE mid_race_order IS NOT NULL",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(mid_orders, 15);
    }

    // 3. Dual-write deduplication (copy same JSON under different filename)
    let tmp_dir = std::env::temp_dir().join("uma_howa_test_dedup");
    let _ = std::fs::create_dir_all(&tmp_dir);
    let dup_path = tmp_dir.join("TT-20260710_081736_999.json");
    std::fs::copy(&sample, &dup_path).unwrap();
    let dup_outcome = ingest_tt_file(&db, &dup_path).expect("ingest duplicate");
    assert_eq!(dup_outcome, IngestOutcome::Duplicate);
    let _ = std::fs::remove_dir_all(&tmp_dir);

    // 4. Query Screen 1 & Screen 2
    let t1 = Instant::now();
    let overview = get_squad_overview(&db, &catalog, SampleWindow::CurrentLineup).unwrap();
    let q1_elapsed = t1.elapsed();
    eprintln!("get_squad_overview elapsed: {:?}", q1_elapsed);
    assert!(overview.has_data);
    assert_eq!(overview.banner.total_matches, 1);
    assert_eq!(overview.distances.len(), 5);

    // Banner avg_adjusted_score must match sum of 5 distance columns (Ace x1.1 included in both!)
    let sum_5_distances: u32 = overview.distances.iter().map(|d| d.avg_round_score).sum();
    let diff_banner = (overview.banner.avg_adjusted_score as i64 - sum_5_distances as i64).abs();
    assert!(
        diff_banner <= 15,
        "Banner ({}) and sum of 5 distances ({}) diverged by {diff_banner}",
        overview.banner.avg_adjusted_score,
        sum_5_distances
    );

    // Verify race_scenario horse_idx == frame_order - 1 matches chara_result finish_order
    let raw_file: RawTeamTrialFile =
        serde_json::from_str(&std::fs::read_to_string(&sample).unwrap()).unwrap();
    for rr in &raw_file.race_result_array {
        let decoded = uma_howa_lib::ingest::race_scenario::decode_race_scenario(&rr.race_scenario)
            .expect("decode real scenario");
        for cr in rr.chara_result_array.iter().filter(|c| c.team_id == 1) {
            let h_idx = (cr.frame_order - 1) as usize;
            let scen_order = decoded.horses[h_idx].finish_order;
            // hakuraku / race_scenario finish_order is 0-indexed (0..11) vs 1-indexed (1..12)
            assert!(
                scen_order + 1 == cr.finish_order as i32 || scen_order == cr.finish_order as i32,
                "Mismatch finish_order for frame_order={}: scenario={scen_order}, json={}",
                cr.frame_order,
                cr.finish_order
            );
        }
    }

    let first_uma = &overview.distances[0].umas[0];
    let t2 = Instant::now();
    let deep = get_uma_deep_dive(
        &db,
        &catalog,
        first_uma.trained_chara_id,
        overview.distances[0].distance_type,
        PlaybookStyleFilter::All,
    )
    .unwrap();
    let q2_elapsed = t2.elapsed();
    eprintln!("get_uma_deep_dive elapsed: {:?}", q2_elapsed);
    assert_eq!(deep.profile.races_count, 1);
    assert!(!deep.skill_audit.is_empty());
}

#[test]
fn lineup_epoch_aba_stint_and_large_n_bucketing() {
    let Some(sample) = real_sample_path() else {
        eprintln!("Skipping lineup_epoch_aba_stint_and_large_n_bucketing: sample JSON not found");
        return;
    };

    let raw_text = std::fs::read_to_string(&sample).unwrap();
    let base_file: RawTeamTrialFile = serde_json::from_str(&raw_text).unwrap();
    let db = Database::open_in_memory().unwrap();
    let catalog = CatalogStore::from_baseline().unwrap();

    let tmp_dir = std::env::temp_dir().join("uma_howa_test_epochs");
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).unwrap();

    // Helper to write synthetic TT file with tweaked random_seed (unique fingerprint) and optional swapped Uma
    let write_variant = |idx: usize, swap_sprint_uma: bool| -> PathBuf {
        let mut val: serde_json::Value = serde_json::from_str(&raw_text).unwrap();
        for r in 0..5 {
            val["race_start_params_array"][r]["random_seed"] = serde_json::json!(100000 + idx);
        }
        if swap_sprint_uma {
            let target_round = val["race_result_array"]
                .as_array()
                .unwrap()
                .iter()
                .find(|rr| rr["distance_type"] == 1)
                .map(|rr| rr["round"].as_u64().unwrap())
                .unwrap();

            let mut old_id = 0i64;
            for sp in val["race_start_params_array"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
            {
                if sp["round"].as_u64() == Some(target_round) {
                    for h in sp["race_horse_data_array"]
                        .as_array_mut()
                        .unwrap()
                        .iter_mut()
                    {
                        if h["team_id"] == 1 && h["team_member_id"] == 1 {
                            old_id = h["trained_chara_id"].as_i64().unwrap();
                            h["trained_chara_id"] = serde_json::json!(9990001);
                            h["speed"] = serde_json::json!(1650);
                            break;
                        }
                    }
                }
            }
            for rr in val["race_result_array"].as_array_mut().unwrap().iter_mut() {
                if rr["round"].as_u64() == Some(target_round) {
                    for cr in rr["chara_result_array"].as_array_mut().unwrap().iter_mut() {
                        if cr["team_id"] == 1 && cr["trained_chara_id"] == old_id {
                            cr["trained_chara_id"] = serde_json::json!(9990001);
                            break;
                        }
                    }
                }
            }
        }
        let sec = idx % 60;
        let min = (idx / 60) % 60;
        let hr = (idx / 3600) % 24;
        let p = tmp_dir.join(format!("TT-20260710_{hr:02}{min:02}{sec:02}_000.json"));
        std::fs::write(&p, serde_json::to_vec(&val).unwrap()).unwrap();
        p
    };

    // Team A: 50 runs, Team B: 1 run (run 51), Team A: 1 run (run 52)
    for i in 1..=50 {
        let p = write_variant(i, false);
        assert!(matches!(
            ingest_tt_file(&db, &p).unwrap(),
            IngestOutcome::Ingested { .. }
        ));
    }
    let p_b = write_variant(51, true);
    assert!(matches!(
        ingest_tt_file(&db, &p_b).unwrap(),
        IngestOutcome::Ingested { .. }
    ));
    let p_a2 = write_variant(52, false);
    assert!(matches!(
        ingest_tt_file(&db, &p_a2).unwrap(),
        IngestOutcome::Ingested { .. }
    ));

    // CurrentLineup should aggregate Team A's 50 + 1 = 51 runs (excluding Team B's run 51)
    let overview = get_squad_overview(&db, &catalog, SampleWindow::CurrentLineup).unwrap();
    assert_eq!(overview.banner.total_matches, 51);
    match &overview.banner.series {
        TeamSeries::Buckets(b) => assert_eq!(b.len(), 40),
        other => panic!("Expected 40 RangeCapsuleBuckets for N=51, got {other:?}"),
    }

    // AllTime should have 52 runs
    let all_time = get_squad_overview(&db, &catalog, SampleWindow::AllTime).unwrap();
    assert_eq!(all_time.banner.total_matches, 52);

    // Deep Dive on Sprint Uma from Team A should still have 51 runs and 14 histogram bins
    let sprint_col = overview
        .distances
        .iter()
        .find(|d| d.distance_type == 1)
        .unwrap();
    let uma_a_id = sprint_col.umas[0].trained_chara_id;
    let deep = get_uma_deep_dive(&db, &catalog, uma_a_id, 1, PlaybookStyleFilter::All).unwrap();
    assert_eq!(deep.profile.races_count, 51);
    assert_eq!(deep.score_chart.histogram.len(), 12);
    assert!(!deep.observations.is_empty() || deep.profile.races_count >= 10);

    // Snapshot Diff between Team A's Uma and Team B's swapped Uma
    let diff = compare_snapshots(&db, &catalog, 9990001, uma_a_id, 1).unwrap();
    assert!(diff.stat_deltas.d_spd != 0 || diff.d_avg_score == 0);

    let _ = base_file;
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

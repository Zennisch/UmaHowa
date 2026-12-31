use super::dto::{RangeCapsuleBucket, ScoreHistogramBin, TeamRunPoint};

pub fn distance_label(distance_type: u8) -> &'static str {
    match distance_type {
        1 => "SPRINT",
        2 => "MILE",
        3 => "MEDIUM",
        4 => "LONG",
        5 => "DIRT",
        _ => "UNKNOWN",
    }
}

pub fn running_style_label(style: u8) -> &'static str {
    match style {
        1 => "FRONT",
        2 => "PACE",
        3 => "LATE",
        4 => "END",
        _ => "UNKNOWN",
    }
}

/// Linear-interpolated percentile on an already-sorted ascending slice.
pub fn percentile_sorted(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let idx = p.clamp(0.0, 1.0) * ((sorted.len() - 1) as f64);
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    if lo == hi {
        sorted[lo]
    } else {
        let frac = idx - (lo as f64);
        sorted[lo] + frac * (sorted[hi] - sorted[lo])
    }
}

pub fn compute_swing_pct(p10: f64, p90: f64, mean: f64) -> f64 {
    if mean <= 0.0 {
        0.0
    } else {
        ((p90 - p10) / (2.0 * mean)) * 100.0
    }
}

pub fn normalize_score(base_score: i64, support_card_bonus: i64, ace_mult: f64) -> u32 {
    let mult = 1.0 + (support_card_bonus as f64) / 10000.0;
    ((base_score as f64) * mult * ace_mult).round().max(0.0) as u32
}

/// Aggregates chronological team runs into `max_buckets` (40) P10–Mean–P90 range capsules.
pub fn build_range_capsules(runs: &[TeamRunPoint], max_buckets: usize) -> Vec<RangeCapsuleBucket> {
    let n = runs.len();
    if n == 0 || max_buckets == 0 {
        return Vec::new();
    }
    let b_count = max_buckets.min(n);
    let mut out = Vec::with_capacity(b_count);

    for i in 0..b_count {
        let start = i * n / b_count;
        let end = ((i + 1) * n / b_count).max(start + 1).min(n);
        let slice = &runs[start..end];

        let mut clean_scores: Vec<f64> = slice
            .iter()
            .filter(|r| !r.used_parfait)
            .map(|r| r.adj_total_score as f64)
            .collect();
        let parfait_count = slice.iter().filter(|r| r.used_parfait).count() as u32;

        // If every run in the bucket used parfait, use all scores so capsule isn't 0
        if clean_scores.is_empty() {
            clean_scores = slice.iter().map(|r| r.adj_total_score as f64).collect();
        }
        clean_scores.sort_by(|a, b| a.total_cmp(b));

        let mean = clean_scores.iter().sum::<f64>() / (clean_scores.len() as f64);
        let p10 = percentile_sorted(&clean_scores, 0.10);
        let p90 = percentile_sorted(&clean_scores, 0.90);

        out.push(RangeCapsuleBucket {
            index: i as u32,
            run_count: slice.len() as u32,
            start_at: slice.first().map(|r| r.captured_at).unwrap_or(0),
            end_at: slice.last().map(|r| r.captured_at).unwrap_or(0),
            p10: p10.round() as u32,
            mean: mean.round() as u32,
            p90: p90.round() as u32,
            parfait_count,
        });
    }

    out
}

/// Builds the fixed 14-bin score histogram (`<30k`, `30-35k`, ..., `85-90k`, `>=90k`).
pub fn build_score_histogram(entries: &[(u32, bool)]) -> Vec<ScoreHistogramBin> {
    let mut bins = Vec::with_capacity(14);
    bins.push(ScoreHistogramBin {
        label: "<30k".to_string(),
        min_inclusive: 0,
        max_exclusive: Some(30_000),
        procced_count: 0,
        missed_count: 0,
    });
    for start in (30_000..90_000).step_by(5_000) {
        let end = start + 5_000;
        bins.push(ScoreHistogramBin {
            label: format!("{}k", start / 1000),
            min_inclusive: start,
            max_exclusive: Some(end),
            procced_count: 0,
            missed_count: 0,
        });
    }
    bins.push(ScoreHistogramBin {
        label: "90k+".to_string(),
        min_inclusive: 90_000,
        max_exclusive: None,
        procced_count: 0,
        missed_count: 0,
    });

    for &(score, unique_procced) in entries {
        let idx = if score < 30_000 {
            0
        } else if score >= 90_000 {
            13
        } else {
            1 + ((score - 30_000) / 5_000) as usize
        };
        if unique_procced {
            bins[idx].procced_count += 1;
        } else {
            bins[idx].missed_count += 1;
        }
    }

    bins
}

#[cfg(test)]
mod tests {
    use super::super::dto::RunTier;
    use super::*;

    #[test]
    fn percentile_and_swing_work_accurately() {
        let vals = vec![10.0, 20.0, 30.0, 40.0, 50.0];
        assert!((percentile_sorted(&vals, 0.0) - 10.0).abs() < 1e-6);
        assert!((percentile_sorted(&vals, 0.5) - 30.0).abs() < 1e-6);
        assert!((percentile_sorted(&vals, 1.0) - 50.0).abs() < 1e-6);

        let swing = compute_swing_pct(35_000.0, 75_000.0, 50_000.0);
        assert!((swing - 40.0).abs() < 1e-6);
    }

    #[test]
    fn range_capsules_split_120_runs_into_40_buckets() {
        let runs: Vec<TeamRunPoint> = (0..120)
            .map(|i| TeamRunPoint {
                match_id: i + 1,
                captured_at: 1_700_000_000 + i * 60,
                adj_total_score: 1_000_000 + (i as u32) * 1000,
                used_parfait: false,
                tier: RunTier::Normal,
            })
            .collect();
        let buckets = build_range_capsules(&runs, 40);
        assert_eq!(buckets.len(), 40);
        assert_eq!(buckets.iter().map(|b| b.run_count).sum::<u32>(), 120);
        assert!(buckets[0].p10 <= buckets[0].mean && buckets[0].mean <= buckets[0].p90);
    }

    #[test]
    fn histogram_always_returns_14_bins() {
        let samples = vec![
            (25_000, false),
            (32_000, false),
            (72_000, true),
            (95_000, true),
        ];
        let hist = build_score_histogram(&samples);
        assert_eq!(hist.len(), 14);
        assert_eq!(hist[0].missed_count, 1);
        assert_eq!(hist[1].missed_count, 1);
        assert_eq!(hist[9].procced_count, 1);
        assert_eq!(hist[13].procced_count, 1);
    }
}

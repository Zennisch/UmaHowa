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

/// Fair in-game-scale normalization:
/// `round(base_score * (1.0 + opp_bonus_rate + support_card_bonus / 10000.0)) + flat_penalty_score`
/// Explicitly excludes Ace (+0.10) bonus to avoid biasing comparisons toward the Ace slot,
/// while applying unscaled flat penalties (e.g. Rushed: `-500`, `-100/s`) after scaling.
pub fn normalize_fair_score_with_penalty(
    base_score: i64,
    flat_penalty_score: i64,
    opp_bonus_rate: f64,
    support_card_bonus: i64,
) -> u32 {
    let mult = 1.0 + opp_bonus_rate.max(0.0) + (support_card_bonus as f64) / 10000.0;
    let scaled = ((base_score as f64) * mult).round() + (flat_penalty_score as f64);
    scaled.max(0.0) as u32
}

/// Fair in-game-scale normalization without flat penalties (for sub-components & team bonuses).
pub fn normalize_fair_score(base_score: i64, opp_bonus_rate: f64, support_card_bonus: i64) -> u32 {
    normalize_fair_score_with_penalty(base_score, 0, opp_bonus_rate, support_card_bonus)
}

/// Formats a rate as `XX.X%` without ever rounding `< 100%` up to `100%`.
pub fn format_rate_pct(procced: usize, total: usize) -> String {
    if total == 0 {
        return "0.0%".to_string();
    }
    if procced >= total {
        return "100%".to_string();
    }
    let pct = ((procced as f64 / total as f64) * 100.0).min(99.9);
    format!("{pct:.1}%")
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

/// Builds a dynamic 12-bin score histogram covering the actual `[min, max]` range of `entries`
/// so all 12 bins utilize 100% of the chart width with zero empty dead space.
pub fn build_score_histogram(entries: &[(u32, bool)]) -> Vec<ScoreHistogramBin> {
    const BIN_COUNT: usize = 12;
    let (lo, bin_w) = if entries.is_empty() {
        (40_000u32, 5_000u32)
    } else {
        let min_s = entries.iter().map(|e| e.0).min().unwrap_or(0);
        let max_s = entries.iter().map(|e| e.0).max().unwrap_or(0);
        let raw_span = max_s.saturating_sub(min_s).max(12_000);
        let raw_step = (raw_span as f64 / BIN_COUNT as f64).ceil() as u32;
        // Snap bin width to a clean multiple of 1,000 or 2,500
        let bin_w = if raw_step <= 2_000 {
            2_000
        } else if raw_step <= 2_500 {
            2_500
        } else {
            raw_step.div_ceil(1_000) * 1_000
        };
        let lo = (min_s / 1_000) * 1_000;
        (lo, bin_w)
    };

    let mut bins = Vec::with_capacity(BIN_COUNT);
    for i in 0..BIN_COUNT {
        let start = lo + (i as u32) * bin_w;
        let end = start + bin_w;
        let label = if start.is_multiple_of(1_000) {
            format!("{}k", start / 1_000)
        } else {
            format!("{:.1}k", start as f64 / 1_000.0)
        };
        bins.push(ScoreHistogramBin {
            label,
            min_inclusive: start,
            max_exclusive: if i + 1 == BIN_COUNT { None } else { Some(end) },
            procced_count: 0,
            missed_count: 0,
        });
    }

    for &(score, unique_procced) in entries {
        let idx = if score <= lo {
            0
        } else {
            (((score - lo) / bin_w) as usize).min(BIN_COUNT - 1)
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
    fn histogram_returns_12_dynamic_bins_covering_all_samples() {
        let samples = vec![
            (55_000, false),
            (62_000, false),
            (72_000, true),
            (89_000, true),
        ];
        let hist = build_score_histogram(&samples);
        assert_eq!(hist.len(), 12);
        let total: u32 = hist.iter().map(|b| b.procced_count + b.missed_count).sum();
        assert_eq!(total, 4);
        assert_eq!(format_rate_pct(461, 464), "99.4%");
        assert_eq!(format_rate_pct(463, 464), "99.8%");
        assert_eq!(format_rate_pct(999, 1000), "99.9%");
        assert_eq!(format_rate_pct(100, 100), "100%");
    }

    #[test]
    fn normalize_fair_score_applies_flat_penalty_after_scaling() {
        // Match #1471 baseline: opp_rate = 1.824393, support_card_bonus = 2743 (+27.43%)
        let opp_rate = (654_134.0 / 211_100.0) - 1.0 - 0.2743;
        // Mejiro Bright (no penalty): 23,100 * 3.098693 = 71,580
        assert_eq!(normalize_fair_score_with_penalty(23_100, 0, opp_rate, 2743), 71_580);
        // Vodka (-1,300 Rushed penalty): round(17,800 * 3.098693) - 1,300 = 53,857
        assert_eq!(normalize_fair_score_with_penalty(17_800, -1_300, opp_rate, 2743), 53_857);
        // Clamped at 0 if penalty exceeds scaled score
        assert_eq!(normalize_fair_score_with_penalty(100, -5_000, opp_rate, 2743), 0);
    }
}

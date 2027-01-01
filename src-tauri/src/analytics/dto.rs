use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(tag = "kind", content = "count", rename_all = "snake_case")]
pub enum SampleWindow {
    CurrentLineup,
    LastN(u32),
    AllTime,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PlaybookStyleFilter {
    All,
    SoloOnly,
    MultiStyleOnly,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UmaStatusFlag {
    Carry,
    Solid,
    Volatile,
    Underperforming,
    LowSample,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunTier {
    HighRoll,
    Normal,
    Bust,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TeamRunPoint {
    pub match_id: i64,
    pub captured_at: i64,
    pub adj_total_score: u32,
    pub used_parfait: bool,
    pub tier: RunTier,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct RangeCapsuleBucket {
    pub index: u32,
    pub run_count: u32,
    pub start_at: i64,
    pub end_at: i64,
    pub p10: u32,
    pub mean: u32,
    pub p90: u32,
    pub parfait_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(tag = "mode", content = "items", rename_all = "snake_case")]
pub enum TeamSeries {
    Individual(Vec<TeamRunPoint>),
    Buckets(Vec<RangeCapsuleBucket>),
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TeamFormBannerDto {
    pub avg_adjusted_score: u32,
    pub p10_score: u32,
    pub p90_score: u32,
    pub delta_vs_prev_window: Option<i32>,
    pub total_matches: u32,
    pub non_parfait_matches: u32,
    pub parfait_matches: u32,
    pub series: TeamSeries,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UmaSquadCardDto {
    pub trained_chara_id: i64,
    pub card_id: u32,
    pub chara_id: u32,
    pub name: String,
    pub color_main: String,
    pub running_style: u8,
    pub running_style_label: String,
    pub is_ace: bool,
    pub races_count: u32,
    pub avg_adjusted_score: u32,
    pub p10_score: u32,
    pub p90_score: u32,
    pub swing_pct: f64,
    pub unique_proc_rate: f64,
    pub avg_finish: f64,
    pub podium_rate: f64,
    pub status_flag: UmaStatusFlag,
    pub primary_tag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct DistanceColumnDto {
    pub distance_type: u8,
    pub distance_label: String,
    pub avg_round_score: u32,
    pub style_comp_tag: String,
    pub issue_count: u32,
    pub umas: Vec<UmaSquadCardDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SquadOverviewDto {
    pub window: SampleWindow,
    pub has_data: bool,
    pub latest_support_card_bonus: i64,
    pub banner: TeamFormBannerDto,
    pub distances: Vec<DistanceColumnDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UmaProfileDto {
    pub trained_chara_id: i64,
    pub card_id: u32,
    pub chara_id: u32,
    pub name: String,
    pub color_main: String,
    pub distance_type: u8,
    pub distance_label: String,
    pub running_style: u8,
    pub running_style_label: String,
    pub is_ace: bool,
    pub speed: u16,
    pub stamina: u16,
    pub power: u16,
    pub guts: u16,
    pub wiz: u16,
    pub aptitudes: Vec<u8>,
    pub races_count: u32,
    pub delta_vs_distance_avg: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ConsistencySummaryDto {
    pub p10_score: u32,
    pub mean_score: u32,
    pub p90_score: u32,
    pub swing_pct: f64,
    pub avg_finish: f64,
    pub podium_rate: f64,
    pub unique_procced_avg: u32,
    pub unique_missed_avg: u32,
    pub unique_procced_count: u32,
    pub unique_missed_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UmaRunBarDto {
    pub match_id: i64,
    pub captured_at: i64,
    pub adj_score: u32,
    pub unique_procced: bool,
    pub finish_order: u8,
    pub flat_penalty_score: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ScoreHistogramBin {
    pub label: String,
    pub min_inclusive: u32,
    pub max_exclusive: Option<u32>,
    pub procced_count: u32,
    pub missed_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ScoreChartDto {
    pub total_runs: u32,
    pub recent_runs: Vec<UmaRunBarDto>,
    pub histogram: Vec<ScoreHistogramBin>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct DataObservationDto {
    pub badge: String,
    pub severity: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TeammateScoreBreakdownDto {
    pub trained_chara_id: i64,
    pub name: String,
    pub running_style_label: String,
    pub is_ace: bool,
    pub is_selected: bool,
    pub races_count: u32,
    pub podium_rate: f64,
    pub placement: u32,
    pub unique_score: u32,
    pub skills: u32,
    pub positioning: u32,
    pub total: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SkillAuditRowDto {
    pub skill_id: u32,
    pub icon_id: i32,
    pub name: String,
    pub rarity: String,
    pub inherited: bool,
    pub procced_count: u32,
    pub total_races: u32,
    pub proc_rate: f64,
    pub avg_trigger_phase: String,
    pub tier: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ArchetypePlaybookRowDto {
    pub skill_id: u32,
    pub icon_id: i32,
    pub name: String,
    pub rarity: String,
    pub proc_rate: f64,
    pub procced_count: u32,
    pub total_races: u32,
    pub distinct_umas_count: u32,
    pub currently_equipped: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UmaSnapshotRowDto {
    pub trained_chara_id: i64,
    pub card_id: u32,
    pub speed: u16,
    pub stamina: u16,
    pub power: u16,
    pub guts: u16,
    pub wiz: u16,
    pub races_count: u32,
    pub avg_adjusted_score: u32,
    pub avg_finish: f64,
    pub unique_proc_rate: f64,
    pub first_seen_at: i64,
    pub last_seen_at: i64,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct StatDeltasDto {
    pub d_spd: i32,
    pub d_sta: i32,
    pub d_pow: i32,
    pub d_guts: i32,
    pub d_wiz: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SkillDiffItemDto {
    pub skill_id: u32,
    pub name: String,
    pub rarity: String,
    pub proc_rate: f64,
    pub procced_count: u32,
    pub total_races: u32,
    pub cost: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SnapshotDiffDto {
    pub base_id: i64,
    pub target_id: i64,
    pub base_stats: Vec<u16>,
    pub target_stats: Vec<u16>,
    pub stat_deltas: StatDeltasDto,
    pub base_skill_count: u32,
    pub target_skill_count: u32,
    pub base_unique_rate: f64,
    pub target_unique_rate: f64,
    pub base_races: u32,
    pub target_races: u32,
    pub d_avg_score: i32,
    pub d_unique_score: i32,
    pub d_skill_count: i32,
    pub base_style_comp: String,
    pub target_style_comp: String,
    pub dropped_reliable_skills: Vec<SkillDiffItemDto>,
    pub added_low_proc_skills: Vec<SkillDiffItemDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UmaDeepDiveDto {
    pub profile: UmaProfileDto,
    pub consistency: ConsistencySummaryDto,
    pub score_chart: ScoreChartDto,
    pub observations: Vec<DataObservationDto>,
    pub teammate_breakdown: Vec<TeammateScoreBreakdownDto>,
    pub skill_audit: Vec<SkillAuditRowDto>,
    pub archetype_playbook: Vec<ArchetypePlaybookRowDto>,
    pub snapshots: Vec<UmaSnapshotRowDto>,
    pub default_diff: Option<SnapshotDiffDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct AppDataStatusDto {
    pub total_matches: u32,
    pub total_snapshots: u32,
    pub captures_dir: String,
    pub db_path: String,
    pub catalog_generated_at: String,
    pub skills_count: u32,
}

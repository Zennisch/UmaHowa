use serde::Deserialize;

/// Raw root payload of `TT-*.json` (compatible with both Howa and horseACT).
#[derive(Debug, Deserialize)]
pub struct RawTeamTrialFile {
    #[serde(default)]
    pub use_item_id_array: Vec<i64>,
    #[serde(default)]
    pub support_card_bonus: i64,
    #[serde(default)]
    pub rp_info: Option<RawRpInfo>,
    #[serde(default)]
    pub race_start_params_array: Vec<RawRaceStartParam>,
    #[serde(default)]
    pub race_result_array: Vec<RawRaceResult>,
    #[serde(default)]
    pub user_trained_chara_array_copy: Vec<RawTrainedCharaCopy>,
}

#[derive(Debug, Deserialize)]
pub struct RawRpInfo {
    #[serde(default)]
    pub current_rp: i64,
    #[serde(default)]
    pub max_rp: i64,
    #[serde(default)]
    pub max_recovery_time: i64,
}

#[derive(Debug, Deserialize)]
pub struct RawRaceStartParam {
    pub round: u8,
    pub race_instance_id: u32,
    #[serde(default)]
    pub season: u8,
    #[serde(default)]
    pub weather: u8,
    #[serde(default)]
    pub ground_condition: u8,
    #[serde(default)]
    pub random_seed: i64,
    #[serde(default)]
    pub self_evaluate: i64,
    #[serde(default)]
    pub opponent_evaluate: i64,
    #[serde(default)]
    pub race_horse_data_array: Vec<RawRaceHorseData>,
}

#[derive(Debug, Deserialize)]
pub struct RawRaceHorseData {
    pub trained_chara_id: i64,
    #[serde(default)]
    pub card_id: u32,
    #[serde(default)]
    pub chara_id: u32,
    #[serde(default = "default_rarity")]
    pub rarity: u8,
    #[serde(default = "default_talent")]
    pub talent_level: u8,
    pub frame_order: u8,
    #[serde(default)]
    pub skill_array: Vec<RawSkillSlot>,
    #[serde(default)]
    pub speed: u16,
    #[serde(default)]
    pub stamina: u16,
    #[serde(default)]
    pub pow: u16,
    #[serde(default)]
    pub guts: u16,
    #[serde(default)]
    pub wiz: u16,
    #[serde(default)]
    pub running_style: u8,
    #[serde(default = "default_motivation")]
    pub motivation: u8,
    #[serde(default)]
    pub team_id: i32,
    #[serde(default)]
    pub team_member_id: i32,
    #[serde(default)]
    pub proper_distance_short: u8,
    #[serde(default)]
    pub proper_distance_mile: u8,
    #[serde(default)]
    pub proper_distance_middle: u8,
    #[serde(default)]
    pub proper_distance_long: u8,
    #[serde(default)]
    pub proper_running_style_nige: u8,
    #[serde(default)]
    pub proper_running_style_senko: u8,
    #[serde(default)]
    pub proper_running_style_sashi: u8,
    #[serde(default)]
    pub proper_running_style_oikomi: u8,
    #[serde(default)]
    pub proper_ground_turf: u8,
    #[serde(default)]
    pub proper_ground_dirt: u8,
}

fn default_rarity() -> u8 {
    3
}
fn default_talent() -> u8 {
    1
}
fn default_motivation() -> u8 {
    3
}

#[derive(Debug, Deserialize)]
pub struct RawSkillSlot {
    pub skill_id: u32,
    #[serde(default = "default_talent")]
    pub level: u8,
}

#[derive(Debug, Deserialize)]
pub struct RawRaceResult {
    pub round: u8,
    pub distance_type: u8,
    #[serde(default)]
    pub race_scenario: String,
    #[serde(default)]
    pub team_score_array: Vec<RawScoreEntry>,
    #[serde(default)]
    pub team_total_score: i64,
    #[serde(default)]
    pub win_type: u8,
    #[serde(default)]
    pub current_consecutive_win_count: u8,
    #[serde(default)]
    pub chara_result_array: Vec<RawCharaResult>,
}

#[derive(Debug, Deserialize)]
pub struct RawCharaResult {
    pub frame_order: u8,
    pub trained_chara_id: i64,
    pub team_id: i32,
    pub finish_order: u8,
    #[serde(default)]
    pub finish_time: i64,
    #[serde(default)]
    pub score_array: Vec<RawScoreEntry>,
}

#[derive(Debug, Deserialize)]
pub struct RawScoreEntry {
    pub raw_score_id: u32,
    #[serde(default)]
    pub num: u32,
    #[serde(default)]
    pub score: i64,
    #[serde(default)]
    pub bonus_array: Vec<RawBonusEntry>,
}

#[derive(Debug, Deserialize)]
pub struct RawBonusEntry {
    #[serde(default)]
    pub score_bonus_id: u32,
    #[serde(default)]
    pub bonus_score: i64,
}

#[derive(Debug, Deserialize)]
pub struct RawTrainedCharaCopy {
    pub trained_chara_id: i64,
    #[serde(default)]
    pub rank_score: u32,
    #[serde(default)]
    pub scenario_id: u32,
    #[serde(default)]
    pub create_time: Option<String>,
    #[serde(default)]
    pub support_card_array: Vec<RawSupportCardCopy>,
    #[serde(default)]
    pub factor_info_array: Vec<RawFactorCopy>,
}

#[derive(Debug, Deserialize)]
pub struct RawSupportCardCopy {
    #[serde(default)]
    pub position: u8,
    #[serde(default)]
    pub support_card_id: u32,
    #[serde(default)]
    pub limit_break_count: u8,
}

#[derive(Debug, Deserialize)]
pub struct RawFactorCopy {
    #[serde(default)]
    pub factor_id: u32,
    #[serde(default)]
    pub level: u8,
}

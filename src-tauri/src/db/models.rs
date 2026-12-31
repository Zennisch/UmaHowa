use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquippedSkill {
    pub id: u32,
    pub lv: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupportCardSlot {
    pub pos: u8,
    pub id: u32,
    pub lb: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactorEntry {
    pub id: u32,
    pub lv: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineupSlotSnapshot {
    pub distance_type: u8,
    pub trained_chara_id: i64,
    pub chara_id: u32,
    pub card_id: u32,
    pub running_style: u8,
    pub is_ace: bool,
}

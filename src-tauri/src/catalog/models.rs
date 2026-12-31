use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CatalogData {
    pub schema_version: u32,
    pub generated_at: String,
    #[serde(default)]
    pub source_hashes: HashMap<String, String>,
    pub characters: HashMap<String, CatalogCharacter>,
    pub cards: HashMap<String, CatalogCard>,
    pub skills: HashMap<String, CatalogSkill>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CatalogCharacter {
    pub name: String,
    pub color_main: String,
    pub color_sub: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CatalogCard {
    pub char_id: u32,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub rarity: u8,
    #[serde(default)]
    pub aptitude: Vec<String>,
    #[serde(default)]
    pub unique_skills: Vec<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CatalogSkill {
    pub icon_id: i32,
    pub name: String,
    #[serde(default)]
    pub desc: String,
    pub rarity: String,
    #[serde(default)]
    pub inherited: bool,
    #[serde(default)]
    pub unreleased_en: bool,
    #[serde(default)]
    pub evolved_from: Option<u32>,
    #[serde(default)]
    pub parent_skill_id: Option<u32>,
    pub activation: String,
    #[serde(default)]
    pub cost: Option<u32>,
    #[serde(default)]
    pub triggers: Vec<CatalogTrigger>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CatalogTrigger {
    #[serde(default)]
    pub precondition: Option<String>,
    #[serde(default)]
    pub condition: String,
    #[serde(default)]
    pub base_time: i32,
    #[serde(default)]
    pub effects: Vec<CatalogEffect>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CatalogEffect {
    #[serde(rename = "type")]
    pub effect_type: i32,
    #[serde(default)]
    pub value: i64,
    #[serde(default)]
    pub target: Option<i32>,
    #[serde(default)]
    pub target_details: Option<serde_json::Value>,
    #[serde(default)]
    pub value_scale: Option<i32>,
    #[serde(default)]
    pub additional_activation: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SkillDictionary {
    pub schema_version: u32,
    pub condition_vars: HashMap<String, ConditionVarDef>,
    pub effect_types: HashMap<String, EffectTypeDef>,
    pub target_types: HashMap<String, String>,
    pub value_scales: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConditionVarDef {
    pub label: String,
    pub kind: String,
    #[serde(default)]
    pub values: Option<HashMap<String, String>>,
    #[serde(default)]
    pub neq_zero: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EffectTypeDef {
    pub label: String,
    pub unit: String,
    pub scale: f64,
    pub kind: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HubManifest {
    pub schema_version: u32,
    pub generated_at: String,
    #[serde(default)]
    pub source_hashes: HashMap<String, String>,
    pub files: HubManifestFiles,
    #[serde(default)]
    pub icons: HubManifestIcons,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HubManifestFiles {
    pub catalog: HubFileDigest,
    pub dictionary: HubFileDigest,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HubFileDigest {
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct HubManifestIcons {
    #[serde(default)]
    pub chara: Vec<u32>,
    #[serde(default)]
    pub skills: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CatalogSyncStatusDto {
    pub updated: bool,
    pub catalog_generated_at: String,
    pub catalog_sha256: String,
    pub skills_count: u32,
    pub cards_count: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum IconKind {
    Chara,
    Skill,
}

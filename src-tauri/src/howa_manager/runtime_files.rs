use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::AppResult;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HowaModulesConfig {
    pub team_trials: bool,
    pub enrich_trained_chara: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HowaConfigV1 {
    pub schema_version: u32,
    pub enabled: bool,
    pub output_dir: Option<String>,
    pub modules: HowaModulesConfig,
    pub diagnostics: bool,
}

impl Default for HowaConfigV1 {
    fn default() -> Self {
        Self {
            schema_version: 1,
            enabled: true,
            output_dir: None,
            modules: HowaModulesConfig {
                team_trials: true,
                enrich_trained_chara: true,
            },
            diagnostics: true,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HowaCoexistenceSnapshot {
    pub hachimi: bool,
    pub horse_act: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HowaStatusSnapshotV1 {
    pub schema_version: u32,
    pub howa_version: String,
    pub state: String,
    pub proxy_mode: bool,
    pub host_process: String,
    pub updated_at: String,
    pub symbol_tier: Option<String>,
    pub resolved_symbols: usize,
    pub coexistence: HowaCoexistenceSnapshot,
    pub modules: BTreeMap<String, String>,
    pub captures_count: u64,
    pub last_capture_at: Option<String>,
    pub degraded_reason: Option<String>,
}

/// Ensures `<game_dir>/howa/config.json` exists and is valid JSON; preserves valid user edits.
pub fn ensure_howa_config(game_dir: &Path) -> AppResult<()> {
    let howa_dir = game_dir.join("howa");
    std::fs::create_dir_all(&howa_dir)?;
    let cfg_path = howa_dir.join("config.json");

    if cfg_path.is_file()
        && let Ok(raw) = std::fs::read_to_string(&cfg_path)
        && serde_json::from_str::<HowaConfigV1>(&raw).is_ok()
    {
        return Ok(());
    }

    let tmp_path = howa_dir.join("config.json.tmp");
    let bytes = serde_json::to_vec_pretty(&HowaConfigV1::default())?;
    std::fs::write(&tmp_path, &bytes)?;
    std::fs::rename(&tmp_path, &cfg_path)?;
    Ok(())
}

/// Reads `<game_dir>/howa/status.json` if present and valid.
pub fn read_howa_status(game_dir: &Path) -> Option<HowaStatusSnapshotV1> {
    let status_path = game_dir.join("howa").join("status.json");
    let raw = std::fs::read_to_string(status_path).ok()?;
    serde_json::from_str::<HowaStatusSnapshotV1>(&raw).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_default_and_status_serde_roundtrip() {
        let cfg = HowaConfigV1::default();
        let json = serde_json::to_string_pretty(&cfg).expect("serialize config");
        let parsed: HowaConfigV1 = serde_json::from_str(&json).expect("deserialize config");
        assert_eq!(cfg, parsed);

        let status_json = r#"{
          "schema_version": 1,
          "howa_version": "0.1.0",
          "state": "active",
          "proxy_mode": true,
          "host_process": "UmamusumePrettyDerby.exe",
          "updated_at": "2027-01-01T00:00:00.000",
          "symbol_tier": "pdb",
          "resolved_symbols": 12,
          "coexistence": { "hachimi": true, "horse_act": false },
          "modules": { "team_trials": "active" },
          "captures_count": 4,
          "last_capture_at": "2027-01-01T00:00:00.000",
          "degraded_reason": null
        }"#;
        let parsed_status: HowaStatusSnapshotV1 =
            serde_json::from_str(status_json).expect("parse status.json");
        assert_eq!(parsed_status.state, "active");
        assert!(parsed_status.coexistence.hachimi);
        assert_eq!(parsed_status.captures_count, 4);
    }
}

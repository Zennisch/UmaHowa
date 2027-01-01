use chrono::Utc;
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::{AppError, AppResult};

use super::Database;

pub const KEY_SKILL_CONDITION_MODE: &str = "skill_condition_mode";
pub const KEY_CLOSE_BEHAVIOR: &str = "close_behavior";
pub const KEY_GAME_DIR_OVERRIDE: &str = "game_dir_override";
pub const KEY_HOWA_CONSENT_ACCEPTED_AT: &str = "howa_consent_accepted_at";
pub const KEY_CATALOG_LAST_SYNCED_AT: &str = "catalog_last_synced_at";

/// Persisted application settings returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct AppSettingsDto {
    pub skill_condition_mode: String,
    pub close_behavior: String,
    pub game_dir_override: String,
    pub howa_consent_accepted: bool,
    pub howa_consent_accepted_at: String,
    pub catalog_last_synced_at: String,
    pub matches_count: u32,
}

/// Partial update payload for `update_app_settings`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
pub struct UpdateAppSettingsInput {
    pub skill_condition_mode: Option<String>,
    pub close_behavior: Option<String>,
    pub game_dir_override: Option<String>,
}

/// Reads a single setting value by key, returning `None` if absent.
pub fn get_setting(db: &Database, key: &str) -> AppResult<Option<String>> {
    let conn = db.conn()?;
    let val = conn
        .query_row(
            "SELECT value FROM app_settings WHERE key = ?1",
            [key],
            |row| row.get(0),
        )
        .optional()?;
    Ok(val)
}

/// Upserts a single setting key/value pair.
pub fn set_setting(db: &Database, key: &str, value: &str) -> AppResult<()> {
    let conn = db.conn()?;
    let now = Utc::now().timestamp();
    conn.execute(
        "INSERT INTO app_settings (key, value, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET
           value = excluded.value,
           updated_at = excluded.updated_at",
        rusqlite::params![key, value, now],
    )?;
    Ok(())
}

/// Loads all application settings with safe defaults and total matches count.
pub fn load_app_settings(db: &Database) -> AppResult<AppSettingsDto> {
    let conn = db.conn()?;
    let mut stmt = conn.prepare("SELECT key, value FROM app_settings")?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;

    let mut skill_condition_mode = "natural".to_string();
    let mut close_behavior = "tray".to_string();
    let mut game_dir_override = String::new();
    let mut howa_consent_accepted_at = String::new();
    let mut catalog_last_synced_at = String::new();

    for row in rows {
        let (k, v) = row?;
        match k.as_str() {
            KEY_SKILL_CONDITION_MODE if v == "natural" || v == "raw" => {
                skill_condition_mode = v;
            }
            KEY_CLOSE_BEHAVIOR if v == "tray" || v == "quit" => {
                close_behavior = v;
            }
            KEY_GAME_DIR_OVERRIDE => {
                game_dir_override = v;
            }
            KEY_HOWA_CONSENT_ACCEPTED_AT => {
                howa_consent_accepted_at = v;
            }
            KEY_CATALOG_LAST_SYNCED_AT => {
                catalog_last_synced_at = v;
            }
            _ => {}
        }
    }

    let matches_count: u32 = conn
        .query_row("SELECT COUNT(*) FROM matches", [], |row| row.get(0))
        .unwrap_or(0);

    Ok(AppSettingsDto {
        skill_condition_mode,
        close_behavior,
        game_dir_override,
        howa_consent_accepted: !howa_consent_accepted_at.trim().is_empty(),
        howa_consent_accepted_at,
        catalog_last_synced_at,
        matches_count,
    })
}

/// Validates and applies a partial settings update, returning the resulting full settings.
pub fn apply_settings_update(
    db: &Database,
    input: UpdateAppSettingsInput,
) -> AppResult<AppSettingsDto> {
    if let Some(mode) = input.skill_condition_mode {
        if mode != "natural" && mode != "raw" {
            return Err(AppError::Validation(format!(
                "Invalid skill_condition_mode '{mode}': expected 'natural' or 'raw'"
            )));
        }
        set_setting(db, KEY_SKILL_CONDITION_MODE, &mode)?;
    }

    if let Some(close) = input.close_behavior {
        if close != "tray" && close != "quit" {
            return Err(AppError::Validation(format!(
                "Invalid close_behavior '{close}': expected 'tray' or 'quit'"
            )));
        }
        set_setting(db, KEY_CLOSE_BEHAVIOR, &close)?;
    }

    if let Some(dir) = input.game_dir_override {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            let exe = std::path::Path::new(trimmed).join("UmamusumePrettyDerby.exe");
            if !exe.is_file() {
                return Err(AppError::Validation(format!(
                    "Selected folder does not contain UmamusumePrettyDerby.exe: {trimmed}"
                )));
            }
        }
        set_setting(db, KEY_GAME_DIR_OVERRIDE, trimmed)?;
    }

    load_app_settings(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_defaults_and_roundtrip() {
        let db = Database::open_in_memory().expect("open db");
        let initial = load_app_settings(&db).expect("load defaults");
        assert_eq!(initial.skill_condition_mode, "natural");
        assert_eq!(initial.close_behavior, "tray");
        assert!(!initial.howa_consent_accepted);
        assert_eq!(initial.matches_count, 0);

        let updated = apply_settings_update(
            &db,
            UpdateAppSettingsInput {
                skill_condition_mode: Some("raw".to_string()),
                close_behavior: Some("quit".to_string()),
                game_dir_override: None,
            },
        )
        .expect("update settings");

        assert_eq!(updated.skill_condition_mode, "raw");
        assert_eq!(updated.close_behavior, "quit");

        let bad = apply_settings_update(
            &db,
            UpdateAppSettingsInput {
                skill_condition_mode: Some("invalid".to_string()),
                ..Default::default()
            },
        );
        assert!(bad.is_err());
    }
}

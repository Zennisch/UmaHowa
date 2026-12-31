pub mod formatter;
pub mod models;
pub mod sync;

use std::collections::HashSet;
use std::path::Path;
use std::sync::RwLock;
use std::sync::atomic::{AtomicU64, Ordering};

use sha2::{Digest, Sha256};

use crate::error::{AppError, AppResult};
use crate::paths::AppPaths;

use self::models::{
    CatalogCard, CatalogCharacter, CatalogData, CatalogSkill, HubManifestIcons, SkillDictionary,
};

const BASELINE_CATALOG_JSON: &str = include_str!("../../assets/catalog.baseline.json");
const BASELINE_DICTIONARY_JSON: &str = include_str!("../../assets/skill-dictionary.baseline.json");

pub struct CatalogSnapshot {
    pub catalog: CatalogData,
    pub dictionary: SkillDictionary,
    pub catalog_sha256: String,
    pub dictionary_sha256: String,
    pub available_chara_icons: HashSet<u32>,
    pub available_skill_icons: HashSet<u32>,
}

/// Thread-safe in-memory store for static game catalog and skill dictionary.
pub struct CatalogStore {
    inner: RwLock<CatalogSnapshot>,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

impl CatalogStore {
    /// Loads cached catalog/dictionary from disk if valid, otherwise falls back to embedded baseline.
    pub fn load_or_baseline(paths: &AppPaths) -> AppResult<Self> {
        let cat_cache = paths.cache_dir.join("catalog.json");
        let dict_cache = paths.cache_dir.join("skill-dictionary.json");
        let manifest_cache = paths.cache_dir.join("manifest.json");

        let cat_bytes = std::fs::read(&cat_cache)
            .ok()
            .filter(|b| serde_json::from_slice::<CatalogData>(b).is_ok());
        let dict_bytes = std::fs::read(&dict_cache)
            .ok()
            .filter(|b| serde_json::from_slice::<SkillDictionary>(b).is_ok());

        let (cat_raw, dict_raw) = match (cat_bytes, dict_bytes) {
            (Some(c), Some(d)) => (c, d),
            _ => (
                BASELINE_CATALOG_JSON.as_bytes().to_vec(),
                BASELINE_DICTIONARY_JSON.as_bytes().to_vec(),
            ),
        };

        let catalog: CatalogData = serde_json::from_slice(&cat_raw)
            .map_err(|e| AppError::Catalog(format!("Failed to parse catalog JSON: {e}")))?;
        let dictionary: SkillDictionary = serde_json::from_slice(&dict_raw)
            .map_err(|e| AppError::Catalog(format!("Failed to parse dictionary JSON: {e}")))?;

        let icons: HubManifestIcons = std::fs::read(&manifest_cache)
            .ok()
            .and_then(|b| serde_json::from_slice::<models::HubManifest>(&b).ok())
            .map(|m| m.icons)
            .unwrap_or_default();

        Ok(Self {
            inner: RwLock::new(CatalogSnapshot {
                catalog,
                dictionary,
                catalog_sha256: sha256_hex(&cat_raw),
                dictionary_sha256: sha256_hex(&dict_raw),
                available_chara_icons: icons.chara.into_iter().collect(),
                available_skill_icons: icons.skills.into_iter().collect(),
            }),
        })
    }

    /// Loads strictly from embedded baseline assets (fast for unit/integration tests).
    pub fn from_baseline() -> AppResult<Self> {
        let catalog: CatalogData = serde_json::from_str(BASELINE_CATALOG_JSON)
            .map_err(|e| AppError::Catalog(format!("Invalid baseline catalog: {e}")))?;
        let dictionary: SkillDictionary = serde_json::from_str(BASELINE_DICTIONARY_JSON)
            .map_err(|e| AppError::Catalog(format!("Invalid baseline dictionary: {e}")))?;

        Ok(Self {
            inner: RwLock::new(CatalogSnapshot {
                catalog,
                dictionary,
                catalog_sha256: sha256_hex(BASELINE_CATALOG_JSON.as_bytes()),
                dictionary_sha256: sha256_hex(BASELINE_DICTIONARY_JSON.as_bytes()),
                available_chara_icons: HashSet::new(),
                available_skill_icons: HashSet::new(),
            }),
        })
    }

    pub fn read(&self) -> AppResult<std::sync::RwLockReadGuard<'_, CatalogSnapshot>> {
        self.inner
            .read()
            .map_err(|e| AppError::Lock(format!("Catalog read lock poisoned: {e}")))
    }

    pub fn write(&self) -> AppResult<std::sync::RwLockWriteGuard<'_, CatalogSnapshot>> {
        self.inner
            .write()
            .map_err(|e| AppError::Lock(format!("Catalog write lock poisoned: {e}")))
    }

    pub fn get_character(&self, char_id: u32) -> Option<CatalogCharacter> {
        let guard = self.inner.read().ok()?;
        guard.catalog.characters.get(&char_id.to_string()).cloned()
    }

    pub fn get_card(&self, card_id: u32) -> Option<CatalogCard> {
        let guard = self.inner.read().ok()?;
        guard.catalog.cards.get(&card_id.to_string()).cloned()
    }

    pub fn get_skill(&self, skill_id: u32) -> Option<CatalogSkill> {
        let guard = self.inner.read().ok()?;
        guard.catalog.skills.get(&skill_id.to_string()).cloned()
    }

    pub fn skill_name(&self, skill_id: u32) -> String {
        self.get_skill(skill_id)
            .map(|s| s.name)
            .unwrap_or_else(|| format!("Skill #{skill_id}"))
    }

    pub fn chara_name_and_color(&self, char_id: u32) -> (String, String) {
        self.get_character(char_id)
            .map(|c| (c.name, c.color_main))
            .unwrap_or_else(|| (format!("Uma #{char_id}"), "#64748B".to_string()))
    }
}

static TMP_WRITE_SEQ: AtomicU64 = AtomicU64::new(0);

pub fn atomic_write_bytes(dest: &Path, bytes: &[u8]) -> AppResult<()> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let seq = TMP_WRITE_SEQ.fetch_add(1, Ordering::Relaxed);
    let stem = dest.file_name().and_then(|n| n.to_str()).unwrap_or("asset");
    let tmp = dest.with_file_name(format!("{stem}.{}.{seq}.tmp", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    if let Err(err) = std::fs::rename(&tmp, dest) {
        if dest.exists() {
            let _ = std::fs::remove_file(dest);
            if let Err(err2) = std::fs::rename(&tmp, dest) {
                let _ = std::fs::remove_file(&tmp);
                return Err(err2.into());
            }
        } else {
            let _ = std::fs::remove_file(&tmp);
            return Err(err.into());
        }
    }
    Ok(())
}

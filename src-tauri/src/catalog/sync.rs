use std::path::PathBuf;

use crate::error::{AppError, AppResult};
use crate::paths::AppPaths;

use super::models::{CatalogData, CatalogSyncStatusDto, HubManifest, IconKind, SkillDictionary};
use super::{CatalogStore, atomic_write_bytes, sha256_hex};

pub const DEFAULT_HUB_BASE_URL: &str = "https://zennisch.github.io/uma-howa-data";

fn is_valid_webp(bytes: &[u8]) -> bool {
    bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP"
}

/// Syncs `manifest.json`, `catalog.json`, and `skill-dictionary.json` from GitHub Pages.
pub async fn sync_catalog_from_hub(
    http: &reqwest::Client,
    hub_base_url: &str,
    paths: &AppPaths,
    store: &CatalogStore,
) -> AppResult<CatalogSyncStatusDto> {
    let base = hub_base_url.trim_end_matches('/');
    let manifest_url = format!("{base}/v1/manifest.json");
    let manifest_bytes = http
        .get(&manifest_url)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;
    let manifest: HubManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| AppError::Catalog(format!("Invalid remote manifest.json: {e}")))?;

    let (cur_cat_sha, cur_dict_sha) = {
        let guard = store.read()?;
        (
            guard.catalog_sha256.clone(),
            guard.dictionary_sha256.clone(),
        )
    };

    let mut updated = false;
    let mut new_catalog: Option<(CatalogData, String)> = None;
    let mut new_dict: Option<(SkillDictionary, String)> = None;

    if manifest.files.catalog.sha256 != cur_cat_sha {
        let url = format!(
            "{base}/{}",
            manifest.files.catalog.path.trim_start_matches('/')
        );
        let bytes = http
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?;
        let digest = sha256_hex(&bytes);
        if digest != manifest.files.catalog.sha256 {
            return Err(AppError::Catalog(format!(
                "Catalog SHA-256 mismatch: expected {}, got {digest}",
                manifest.files.catalog.sha256
            )));
        }
        let parsed: CatalogData = serde_json::from_slice(&bytes)?;
        atomic_write_bytes(&paths.cache_dir.join("catalog.json"), &bytes)?;
        new_catalog = Some((parsed, digest));
        updated = true;
    }

    if manifest.files.dictionary.sha256 != cur_dict_sha {
        let url = format!(
            "{base}/{}",
            manifest.files.dictionary.path.trim_start_matches('/')
        );
        let bytes = http
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?;
        let digest = sha256_hex(&bytes);
        if digest != manifest.files.dictionary.sha256 {
            return Err(AppError::Catalog(format!(
                "Dictionary SHA-256 mismatch: expected {}, got {digest}",
                manifest.files.dictionary.sha256
            )));
        }
        let parsed: SkillDictionary = serde_json::from_slice(&bytes)?;
        atomic_write_bytes(&paths.cache_dir.join("skill-dictionary.json"), &bytes)?;
        new_dict = Some((parsed, digest));
        updated = true;
    }

    atomic_write_bytes(&paths.cache_dir.join("manifest.json"), &manifest_bytes)?;

    let mut guard = store.write()?;
    if let Some((cat, sha)) = new_catalog {
        guard.catalog = cat;
        guard.catalog_sha256 = sha;
    }
    if let Some((dict, sha)) = new_dict {
        guard.dictionary = dict;
        guard.dictionary_sha256 = sha;
    }
    guard.available_chara_icons = manifest.icons.chara.into_iter().collect();
    guard.available_skill_icons = manifest.icons.skills.into_iter().collect();

    Ok(CatalogSyncStatusDto {
        updated,
        catalog_generated_at: guard.catalog.generated_at.clone(),
        catalog_sha256: guard.catalog_sha256.clone(),
        skills_count: guard.catalog.skills.len() as u32,
        cards_count: guard.catalog.cards.len() as u32,
    })
}

/// Ensures a `.webp` icon is cached locally; lazily downloads from GitHub Pages if missing.
pub async fn ensure_icon_cached(
    http: &reqwest::Client,
    hub_base_url: &str,
    paths: &AppPaths,
    store: &CatalogStore,
    kind: IconKind,
    id: u32,
) -> Option<PathBuf> {
    let (local_path, subpath, allowed) = {
        let guard = store.read().ok()?;
        match kind {
            IconKind::Chara => (
                paths.icons_chara_dir.join(format!("{id}.webp")),
                format!("v1/icons/chara/{id}.webp"),
                guard.available_chara_icons.is_empty() || guard.available_chara_icons.contains(&id),
            ),
            IconKind::Skill => (
                paths.icons_skills_dir.join(format!("{id}.webp")),
                format!("v1/icons/skills/{id}.webp"),
                guard.available_skill_icons.is_empty() || guard.available_skill_icons.contains(&id),
            ),
        }
    };

    if local_path.exists() {
        return Some(local_path);
    }
    if !allowed {
        return None;
    }

    let url = format!("{}/{}", hub_base_url.trim_end_matches('/'), subpath);
    let resp = http.get(&url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let bytes = resp.bytes().await.ok()?;
    if !is_valid_webp(&bytes) {
        return None;
    }
    if atomic_write_bytes(&local_path, &bytes).is_ok() {
        Some(local_path)
    } else {
        None
    }
}

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use specta::Type;

use crate::error::{AppError, AppResult};

const HOWA_LATEST_RELEASE_API: &str = "https://api.github.com/repos/Zennisch/Howa/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct HowaReleaseInfoDto {
    pub tag_name: String,
    pub version: String,
    pub published_at: String,
    pub html_url: String,
    pub dll_url: String,
    pub sha256sums_url: String,
    pub update_available: bool,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    published_at: Option<String>,
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

/// Normalizes a version string (strips leading `'v'` and optional Windows 4th revision `.0`).
pub fn normalize_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split('-').next().unwrap_or(trimmed);
    let mut parts = core.split('.');
    let major: u64 = parts.next()?.parse().ok()?;
    let minor: u64 = parts.next()?.parse().ok()?;
    let patch: u64 = parts.next()?.parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(installed: Option<&str>, latest_tag: &str) -> bool {
    let Some(inst) = installed.and_then(normalize_semver) else {
        return false;
    };
    let Some(latest) = normalize_semver(latest_tag) else {
        return false;
    };
    latest > inst
}

/// Parses `SHA256SUMS.txt` and returns the lowercase 64-char hex digest for `target_filename`.
pub fn parse_sha256sums(text: &str, target_filename: &str) -> Option<String> {
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // Standard GNU sha256sum: "<hex>  version.dll" or "<hex> *version.dll"
        let mut parts = line.split_whitespace();
        let Some(first) = parts.next() else {
            continue;
        };
        if first.len() == 64
            && first.bytes().all(|b| b.is_ascii_hexdigit())
            && let Some(file_part) = parts.next()
        {
            let clean_name = file_part.trim_start_matches('*');
            let basename = Path::new(clean_name)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(clean_name);
            if basename.eq_ignore_ascii_case(target_filename) {
                return Some(first.to_ascii_lowercase());
            }
        }
    }
    None
}

/// Fetches the latest `Zennisch/Howa` GitHub release metadata.
pub async fn fetch_latest_howa_release(
    http: &reqwest::Client,
    installed_version: Option<&str>,
) -> AppResult<HowaReleaseInfoDto> {
    let resp = http
        .get(HOWA_LATEST_RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?
        .error_for_status()
        .map_err(|e| AppError::Howa(format!("Failed to query Howa GitHub release: {e}")))?;

    let rel: GitHubRelease = resp.json().await?;
    let dll_asset = rel
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("version.dll"))
        .ok_or_else(|| AppError::Howa("Release is missing version.dll asset".to_string()))?;
    let sums_asset = rel
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .ok_or_else(|| AppError::Howa("Release is missing SHA256SUMS.txt asset".to_string()))?;

    let version = rel.tag_name.trim_start_matches(['v', 'V']).to_string();
    let update_available = is_newer_version(installed_version, &rel.tag_name);

    Ok(HowaReleaseInfoDto {
        tag_name: rel.tag_name,
        version,
        published_at: rel.published_at.unwrap_or_default(),
        html_url: rel.html_url,
        dll_url: dll_asset.browser_download_url.clone(),
        sha256sums_url: sums_asset.browser_download_url.clone(),
        update_available,
    })
}

/// Downloads `version.dll` and `SHA256SUMS.txt` into `staging_dir` and verifies SHA-256.
pub async fn download_and_verify_dll(
    http: &reqwest::Client,
    release: &HowaReleaseInfoDto,
    staging_dir: &Path,
) -> AppResult<PathBuf> {
    if !release.dll_url.starts_with("https://") || !release.sha256sums_url.starts_with("https://") {
        return Err(AppError::Howa(
            "Refusing to download Howa assets from non-HTTPS URL.".to_string(),
        ));
    }

    std::fs::create_dir_all(staging_dir)?;

    let sums_text = http
        .get(&release.sha256sums_url)
        .timeout(Duration::from_secs(20))
        .send()
        .await?
        .error_for_status()
        .map_err(|e| AppError::Howa(format!("Failed to download SHA256SUMS.txt: {e}")))?
        .text()
        .await?;

    let expected_sha = parse_sha256sums(&sums_text, "version.dll").ok_or_else(|| {
        AppError::Howa("SHA256SUMS.txt does not contain an entry for version.dll".to_string())
    })?;

    let dll_bytes = http
        .get(&release.dll_url)
        .timeout(Duration::from_secs(60))
        .send()
        .await?
        .error_for_status()
        .map_err(|e| AppError::Howa(format!("Failed to download version.dll: {e}")))?
        .bytes()
        .await?;

    let actual_sha = hex::encode(Sha256::digest(&dll_bytes));
    if actual_sha != expected_sha {
        return Err(AppError::Howa(format!(
            "SHA-256 verification failed for version.dll (expected {expected_sha}, got {actual_sha})"
        )));
    }

    let part_path = staging_dir.join("version.dll.part");
    let final_path = staging_dir.join("version.dll");
    std::fs::write(&part_path, &dll_bytes)?;
    std::fs::rename(&part_path, &final_path)?;

    Ok(final_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sha256sums_variants() {
        let valid =
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  version.dll\n";
        assert_eq!(
            parse_sha256sums(valid, "version.dll").as_deref(),
            Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
        );

        let star =
            "ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789 *dist/version.dll\n";
        assert_eq!(
            parse_sha256sums(star, "version.dll").as_deref(),
            Some("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789")
        );

        assert!(parse_sha256sums("deadbeef version.dll", "version.dll").is_none());
    }

    #[test]
    fn compares_semver_cleanly() {
        assert!(is_newer_version(Some("0.1.0.0"), "v0.2.0"));
        assert!(!is_newer_version(Some("0.1.0.0"), "v0.1.0"));
        assert!(!is_newer_version(None, "v0.1.0"));
    }
}

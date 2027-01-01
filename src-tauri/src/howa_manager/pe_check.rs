use std::path::Path;

use pelite::PeFile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DllOwnership {
    NotPresent,
    Howa { version: Option<String> },
    ThirdParty { product_name: Option<String> },
    Unreadable { reason: String },
}

/// Inspects a PE file's Windows VersionInfo resource in pure Rust (read-only, zero Win32 FFI).
pub fn inspect_version_dll(dll_path: &Path) -> DllOwnership {
    if !dll_path.exists() {
        return DllOwnership::NotPresent;
    }

    let bytes = match std::fs::read(dll_path) {
        Ok(b) => b,
        Err(err) => {
            return DllOwnership::Unreadable {
                reason: format!("Failed to read version.dll: {err}"),
            };
        }
    };

    classify_pe_bytes(&bytes)
}

/// Classifies raw PE bytes as Howa vs ThirdParty based on `ProductName` / `FileVersion`.
pub fn classify_pe_bytes(bytes: &[u8]) -> DllOwnership {
    let pe = match PeFile::from_bytes(bytes) {
        Ok(pe) => pe,
        Err(err) => {
            return DllOwnership::Unreadable {
                reason: format!("Invalid PE binary: {err}"),
            };
        }
    };

    let Ok(resources) = pe.resources() else {
        return DllOwnership::ThirdParty { product_name: None };
    };

    let Ok(version_info) = resources.version_info() else {
        return DllOwnership::ThirdParty { product_name: None };
    };

    let mut product_name: Option<String> = None;
    let mut file_version: Option<String> = None;

    for lang in version_info.translation() {
        version_info.strings(*lang, |k, v| {
            let val = v.trim();
            if val.is_empty() {
                return;
            }
            if k.eq_ignore_ascii_case("ProductName") && product_name.is_none() {
                product_name = Some(val.to_string());
            } else if (k.eq_ignore_ascii_case("ProductVersion")
                || k.eq_ignore_ascii_case("FileVersion"))
                && file_version.is_none()
            {
                file_version = Some(val.to_string());
            }
        });
    }

    if product_name
        .as_deref()
        .is_some_and(|p| p.eq_ignore_ascii_case("Howa"))
    {
        DllOwnership::Howa {
            version: file_version,
        }
    } else {
        DllOwnership::ThirdParty { product_name }
    }
}

/// Detects whether Hachimi Edge (`winhttp.dll` or `hachimi/`) is present in the game folder.
pub fn detect_hachimi_coexistence(game_dir: &Path) -> bool {
    game_dir.join("winhttp.dll").is_file() || game_dir.join("hachimi").is_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_is_not_present() {
        let dir = std::env::temp_dir().join("umahowa_missing_pe_test_dir");
        let missing = dir.join("version.dll");
        assert_eq!(inspect_version_dll(&missing), DllOwnership::NotPresent);
    }

    #[test]
    fn invalid_pe_bytes_are_unreadable() {
        let res = classify_pe_bytes(b"not a valid pe binary");
        assert!(matches!(res, DllOwnership::Unreadable { .. }));
    }
}

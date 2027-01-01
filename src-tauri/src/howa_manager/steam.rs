use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameDirSource {
    Override,
    SteamVdf,
    NotFound,
}

#[derive(Debug, Clone)]
pub struct ResolvedGameDir {
    pub path: Option<PathBuf>,
    pub source: GameDirSource,
}

/// Checks whether a directory looks like a valid Umamusume: Pretty Derby installation.
pub fn validate_game_dir(dir: &Path) -> bool {
    dir.join("UmamusumePrettyDerby.exe").is_file()
}

/// Parses Steam's `libraryfolders.vdf` text and extracts all `"path"` values.
pub fn parse_library_folders_vdf(vdf_text: &str) -> Vec<PathBuf> {
    let mut libraries = Vec::new();
    let mut seen = HashSet::new();

    for raw_line in vdf_text.lines() {
        let line = raw_line.trim();
        // Match lines like: "path"		"D:\\06_Game\\Valve.Steam"
        if !line.starts_with("\"path\"") {
            continue;
        }
        let rest = line["\"path\"".len()..].trim();
        if let Some(stripped) = rest.strip_prefix('"')
            && let Some(end_idx) = stripped.rfind('"')
        {
            let raw_val = &stripped[..end_idx];
            let unescaped = raw_val.replace("\\\\", "\\");
            if !unescaped.is_empty() {
                let key = unescaped.to_ascii_lowercase();
                if seen.insert(key) {
                    libraries.push(PathBuf::from(unescaped));
                }
            }
        }
    }

    libraries
}

#[cfg(windows)]
fn candidate_steam_roots() -> Vec<PathBuf> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    let mut roots = Vec::new();
    let mut seen = HashSet::new();

    let mut push_root = |p: String| {
        let trimmed = p.trim();
        if !trimmed.is_empty() && seen.insert(trimmed.to_ascii_lowercase()) {
            roots.push(PathBuf::from(trimmed));
        }
    };

    if let Ok(hkcu) = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam")
        && let Ok(path) = hkcu.get_value::<String, _>("SteamPath")
    {
        push_root(path.replace('/', "\\"));
    }

    if let Ok(hklm) =
        RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey("SOFTWARE\\WOW6432Node\\Valve\\Steam")
        && let Ok(path) = hklm.get_value::<String, _>("InstallPath")
    {
        push_root(path);
    }

    if let Ok(hklm) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey("SOFTWARE\\Valve\\Steam")
        && let Ok(path) = hklm.get_value::<String, _>("InstallPath")
    {
        push_root(path);
    }

    push_root(r"C:\Program Files (x86)\Steam".to_string());
    push_root(r"C:\Program Files\Steam".to_string());
    roots
}

#[cfg(not(windows))]
fn candidate_steam_roots() -> Vec<PathBuf> {
    Vec::new()
}

/// Resolves the game directory using `override_dir` first, then Steam VDF auto-discovery.
pub fn resolve_game_dir(override_dir: &str) -> ResolvedGameDir {
    let trimmed = override_dir.trim();
    if !trimmed.is_empty() {
        let p = PathBuf::from(trimmed);
        if validate_game_dir(&p) {
            return ResolvedGameDir {
                path: Some(p),
                source: GameDirSource::Override,
            };
        }
    }

    let mut library_candidates = Vec::new();
    let mut seen_libs = HashSet::new();

    for steam_root in candidate_steam_roots() {
        let vdf_path = steam_root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(vdf_text) = std::fs::read_to_string(&vdf_path) {
            for lib in parse_library_folders_vdf(&vdf_text) {
                let key = lib.to_string_lossy().to_ascii_lowercase();
                if seen_libs.insert(key) {
                    library_candidates.push(lib);
                }
            }
        }
        let root_key = steam_root.to_string_lossy().to_ascii_lowercase();
        if seen_libs.insert(root_key) {
            library_candidates.push(steam_root);
        }
    }

    for lib in library_candidates {
        let game_dir = lib
            .join("steamapps")
            .join("common")
            .join("UmamusumePrettyDerby");
        if validate_game_dir(&game_dir) {
            return ResolvedGameDir {
                path: Some(game_dir),
                source: GameDirSource::SteamVdf,
            };
        }
    }

    ResolvedGameDir {
        path: None,
        source: GameDirSource::NotFound,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiple_steam_libraries_and_unescapes() {
        let sample = r#"
"libraryfolders"
{
    "0"
    {
        "path"		"C:\\Program Files (x86)\\Steam"
        "label"		""
        "apps"
        {
            "228980"		"512"
        }
    }
    "1"
    {
        "path"		"D:\\06_Game\\Valve.Steam"
        "apps"
        {
            "3224770"		"12345"
        }
    }
}
"#;
        let libs = parse_library_folders_vdf(sample);
        assert_eq!(libs.len(), 2);
        assert_eq!(libs[0], PathBuf::from(r"C:\Program Files (x86)\Steam"));
        assert_eq!(libs[1], PathBuf::from(r"D:\06_Game\Valve.Steam"));
    }

    #[test]
    fn handles_missing_or_empty_vdf() {
        assert!(parse_library_folders_vdf("").is_empty());
        assert!(parse_library_folders_vdf("\"libraryfolders\" { }").is_empty());
    }
}

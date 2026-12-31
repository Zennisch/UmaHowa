use std::path::{Path, PathBuf};

/// Resolved filesystem paths under `%LOCALAPPDATA%\UmaHowa` (or custom root for tests).
#[derive(Debug, Clone)]
pub struct AppPaths {
    pub root_dir: PathBuf,
    pub db_path: PathBuf,
    pub cache_dir: PathBuf,
    pub icons_chara_dir: PathBuf,
    pub icons_skills_dir: PathBuf,
    pub captures_dir: PathBuf,
}

impl AppPaths {
    /// Resolves default platform paths (`%LOCALAPPDATA%\UmaHowa` on Windows).
    pub fn default_paths() -> Self {
        let base = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("UmaHowa");
        Self::from_root(&base)
    }

    /// Builds all subpaths relative to a given root directory.
    pub fn from_root(root: &Path) -> Self {
        let cache_dir = root.join("cache");
        let icons_dir = cache_dir.join("icons");
        Self {
            root_dir: root.to_path_buf(),
            db_path: root.join("umahowa.db"),
            cache_dir,
            icons_chara_dir: icons_dir.join("chara"),
            icons_skills_dir: icons_dir.join("skills"),
            captures_dir: root.join("captures").join("Team trials"),
        }
    }

    /// Ensures all required directories exist on disk.
    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.root_dir)?;
        std::fs::create_dir_all(&self.cache_dir)?;
        std::fs::create_dir_all(&self.icons_chara_dir)?;
        std::fs::create_dir_all(&self.icons_skills_dir)?;
        std::fs::create_dir_all(&self.captures_dir)?;
        Ok(())
    }
}

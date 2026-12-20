//! Where SproutTuber keeps its files, and how imported images are stored.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use directories::ProjectDirs;

/// Per-user data folder. Set `SPROUTTUBER_HOME` to override (portable installs, tests).
pub fn app_dir() -> PathBuf {
    if let Some(custom) = std::env::var_os("SPROUTTUBER_HOME") {
        return PathBuf::from(custom);
    }
    ProjectDirs::from("", "", "SproutTuber")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("sprouttuber-data"))
}

pub fn settings_file(app_dir: &Path) -> PathBuf {
    app_dir.join("settings.json")
}

/// Turn a stored relative path into an absolute one.
pub fn resolve(app_dir: &Path, rel: &str) -> PathBuf {
    app_dir.join(rel)
}

/// Copy `src` into the library under a name that cannot collide with an
/// existing file, so nothing the user owns is ever overwritten.
/// Returns the path relative to `app_dir`, using forward slashes.
pub fn copy_into_library(app_dir: &Path, character_id: &str, key: &str, src: &Path) -> Result<String> {
    let dir = app_dir.join("characters").join(character_id);
    std::fs::create_dir_all(&dir).with_context(|| format!("couldn't create {}", dir.display()))?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let mut n = 0u32;
    let (file_name, dest) = loop {
        let name = if n == 0 { format!("{key}-{stamp}.png") } else { format!("{key}-{stamp}-{n}.png") };
        let dest = dir.join(&name);
        if !dest.exists() {
            break (name, dest);
        }
        n += 1;
    };
    std::fs::copy(src, &dest).with_context(|| format!("couldn't copy {}", src.display()))?;
    Ok(format!("characters/{character_id}/{file_name}"))
}

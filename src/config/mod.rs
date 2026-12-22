use std::env;
use std::path::PathBuf;

use crate::Result;

pub const APP_NAME: &str = "bookmark";
const DB_NAME: &str = "data.db";

/// Returns the fixed absolute path of the database.
pub fn db_path() -> Result<PathBuf> {
    let dir = cache_dir().map_err(|e| format!("cannot determine the database location: {e}"))?;
    Ok(dir.join(APP_NAME).join(DB_NAME))
}

fn env_path(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

#[cfg(windows)]
fn cache_dir() -> Result<PathBuf> {
    Ok(env_path("LocalAppData").ok_or("%LocalAppData% is not defined")?)
}

#[cfg(target_os = "macos")]
fn cache_dir() -> Result<PathBuf> {
    let home = env_path("HOME").ok_or("$HOME is not defined")?;
    Ok(home.join("Library/Caches"))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn cache_dir() -> Result<PathBuf> {
    if let Some(dir) = env_path("XDG_CACHE_HOME") {
        if dir.is_relative() {
            return Err("path in $XDG_CACHE_HOME is relative".into());
        }
        return Ok(dir);
    }
    let home = env_path("HOME").ok_or("neither $XDG_CACHE_HOME nor $HOME are defined")?;
    Ok(home.join(".cache"))
}

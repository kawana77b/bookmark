mod settings;

use std::env;
use std::path::PathBuf;

use crate::Result;
pub use settings::{PickerSettings, Settings};

pub const APP_NAME: &str = "bookmark";
const DB_NAME: &str = "data.db";
const CONFIG_NAME: &str = "config.toml";

/// Returns the fixed absolute path of the database.
pub fn db_path() -> Result<PathBuf> {
    let dir = cache_dir().map_err(|e| format!("cannot determine the database location: {e}"))?;

    Ok(dir.join(APP_NAME).join(DB_NAME))
}

/// Returns the fixed absolute path of the config file, which may not exist.
pub fn config_path() -> Result<PathBuf> {
    let dir = config_dir().map_err(|e| format!("cannot determine the config location: {e}"))?;

    Ok(dir.join(APP_NAME).join(CONFIG_NAME))
}

/// Reads the settings from the config file.
/// A mistake in it must not prevent the use of this tool, so it only causes a warning.
pub fn load() -> Settings {
    let result = config_path().and_then(|path| {
        Settings::read(&path)
            .map_err(|e| format!("{}: {}", path.display(), e.to_string().trim_end()).into())
    });
    result.unwrap_or_else(|e| {
        eprintln!("Warning: the config file is ignored: {e}");
        Settings::default()
    })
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

#[cfg(windows)]
fn config_dir() -> Result<PathBuf> {
    Ok(env_path("AppData").ok_or("%AppData% is not defined")?)
}

#[cfg(not(windows))]
fn cache_dir() -> Result<PathBuf> {
    xdg_dir("XDG_CACHE_HOME", ".cache")
}

#[cfg(not(windows))]
fn config_dir() -> Result<PathBuf> {
    xdg_dir("XDG_CONFIG_HOME", ".config")
}

/// Returns the directory in the environment variable, or the default one in the home directory.
#[cfg(not(windows))]
fn xdg_dir(name: &str, default: &str) -> Result<PathBuf> {
    if let Some(dir) = env_path(name) {
        if dir.is_relative() {
            return Err(format!("path in ${name} is relative").into());
        }
        return Ok(dir);
    }
    let home = env_path("HOME").ok_or_else(|| format!("neither ${name} nor $HOME are defined"))?;
    Ok(home.join(default))
}

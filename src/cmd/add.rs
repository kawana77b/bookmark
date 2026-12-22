use std::env;
use std::io::{self, Write};
use std::path::PathBuf;

use owo_colors::OwoColorize;

use super::open_repository;
use crate::Result;

pub fn run() -> Result<()> {
    let wd = working_dir()?;
    let repo = open_repository()?;

    if repo.find_by_path(&wd)?.is_some() {
        return Err("directory is already registered".into());
    }
    repo.add(&wd)?;

    writeln!(anstream::stdout(), "bookmarked: {}", wd.display().yellow())?;

    Ok(())
}

/// Returns the current working directory.
/// Prefers the path shown in the shell ($PWD) when it goes through a symbolic link.
fn working_dir() -> io::Result<PathBuf> {
    #[cfg(unix)]
    if let Some(pwd) = env::var_os("PWD").map(PathBuf::from) {
        use std::os::unix::fs::MetadataExt;

        if pwd.is_absolute()
            && let (Ok(a), Ok(b)) = (pwd.metadata(), PathBuf::from(".").metadata())
            && (a.dev(), a.ino()) == (b.dev(), b.ino())
        {
            return Ok(pwd);
        }
    }

    env::current_dir()
}

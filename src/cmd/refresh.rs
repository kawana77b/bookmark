use std::io::Write;

use owo_colors::OwoColorize;

use super::open_repository;
use crate::Result;

pub fn run() -> Result<()> {
    let mut repo = open_repository()?;

    let mut dirs = repo.find_all()?;
    dirs.retain(|d| d.is_missing());
    repo.remove_range(&dirs)?;

    writeln!(
        anstream::stdout(),
        "{}",
        "database has been refreshed".cyan()
    )?;

    Ok(())
}

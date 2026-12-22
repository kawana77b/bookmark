use std::io::{self, Write};

use owo_colors::OwoColorize;

use super::{choose_directory, open_repository};
use crate::{Result, peco};

pub fn run() -> Result<()> {
    let peco = peco::find()?;
    let repo = open_repository()?;

    let Some(dir) = choose_directory(&peco, &repo)? else {
        return Ok(());
    };

    let mut out = anstream::stdout();
    writeln!(out, "path: {}\n", dir.path.display())?;
    write!(out, "Do you want to delete it? (y/n): ")?;
    out.flush()?;

    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    writeln!(out)?;

    if answer.trim().eq_ignore_ascii_case("y") {
        repo.remove(&dir)?;
        writeln!(out, "{}", "remove from database".yellow())?;
    }

    Ok(())
}

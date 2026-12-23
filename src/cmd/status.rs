use std::io::Write;

use owo_colors::{AnsiColors, OwoColorize};

use crate::{Result, config};

pub fn run() -> Result<()> {
    let db_path = config::db_path()?;
    let config_path = config::config_path()?;

    let mut out = anstream::stdout();
    writeln!(out, "DATABASE PATH:\n  {}\n", db_path.display())?;
    writeln!(out, "DATABASE EXISTS:\n  {}\n", colored(db_path.is_file()))?;
    writeln!(
        out,
        "CONFIG PATH (optional):\n  {}\n",
        config_path.display()
    )?;
    writeln!(out, "CONFIG EXISTS:\n  {}", colored(config_path.is_file()))?;

    Ok(())
}

fn colored(value: bool) -> String {
    let color = if value {
        AnsiColors::BrightGreen
    } else {
        AnsiColors::BrightRed
    };
    value.color(color).to_string()
}

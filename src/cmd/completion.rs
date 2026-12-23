use std::io::{self, Write};

use clap::Command;

use super::init::Shell;
use crate::{Result, config};

impl From<Shell> for clap_complete::Shell {
    fn from(shell: Shell) -> Self {
        match shell {
            Shell::Bash => Self::Bash,
            Shell::Fish => Self::Fish,
            Shell::Pwsh => Self::PowerShell,
        }
    }
}

pub fn run(shell: Shell, mut command: Command) -> Result<()> {
    // Generate into a buffer, since `generate` panics if writing fails
    let mut script = Vec::new();
    clap_complete::generate(
        clap_complete::Shell::from(shell),
        &mut command,
        config::APP_NAME,
        &mut script,
    );
    io::stdout().write_all(&script)?;

    Ok(())
}

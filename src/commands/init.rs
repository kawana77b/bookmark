use std::io::{self, Write};

use clap::ValueEnum;

use crate::{Result, config, database};

#[derive(Clone, Copy, ValueEnum)]
pub enum Shell {
    Bash,
    Fish,
    #[value(name = "powershell")]
    Pwsh,
}

impl Shell {
    /// シェルに読み込ませる関数の定義
    fn functions(self) -> &'static str {
        match self {
            Self::Bash => include_str!("../../template/bash.sh"),
            Self::Fish => include_str!("../../template/fish.fish"),
            Self::Pwsh => include_str!("../../template/powershell.ps1"),
        }
    }

    /// シェルのプロファイルに書く設定
    fn profile(self) -> &'static str {
        match self {
            Self::Bash => r#"eval "$(bookmark init bash)""#,
            Self::Fish => "bookmark init fish | source",
            Self::Pwsh => "Invoke-Expression (& {\n    (bookmark init powershell | Out-String)\n})",
        }
    }
}

pub fn run(shell: Shell, profile: bool) -> Result<()> {
    database::initialize(&config::db_path()?)?;

    let mut out = io::stdout();
    if profile {
        writeln!(out, "{}", shell.profile())?;
    } else {
        writeln!(out, "\n{}\n", shell.functions())?;
    }

    Ok(())
}

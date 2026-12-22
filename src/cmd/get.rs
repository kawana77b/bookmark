use std::io::{self, Write};

use super::{choose_directory, open_repository};
use crate::directory::path_to_bytes;
use crate::{Result, config, peco};

pub fn run() -> Result<()> {
    let peco = peco::find()?;
    let repo = open_repository()?;

    // Write the path unmodified, since the shell reads this output
    let mut out = io::stdout();
    let Some(dir) = choose_directory(&peco, &repo)? else {
        // Print an empty line when nothing was selected
        return Ok(writeln!(out)?);
    };

    if !dir.exists() {
        return Err(format!(
            "directory is not available: {}. run '{} refresh' to remove missing directories",
            dir.path.display(),
            config::APP_NAME
        )
        .into());
    }

    out.write_all(&path_to_bytes(&dir.path))?;
    writeln!(out)?;

    Ok(())
}

use std::io::{self, Write};

use super::{choose_directory, open_repository};
use crate::directory::path_to_bytes;
use crate::{Result, config, peco};

pub fn run() -> Result<()> {
    let peco = peco::find()?;
    let repo = open_repository()?;

    // シェルが読み取る出力のため、パスを加工せずそのまま書き込む
    let mut out = io::stdout();
    let Some(dir) = choose_directory(&peco, &repo)? else {
        // 選択されなかった場合は空行を出力する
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

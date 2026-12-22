use std::env;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::Result;

const CMD_PECO: &str = "peco";

/// pecoの実行ファイルを探します。使えなければエラーを返します
pub fn find() -> Result<PathBuf> {
    let path = env::var_os("PATH").unwrap_or_default();
    env::split_paths(&path)
        // カレントディレクトリに置かれたファイルを誤って実行しないよう、相対パスは無視する
        .filter(|dir| dir.is_absolute())
        .flat_map(|dir| candidates(&dir))
        .find(|file| is_executable(file))
        .ok_or_else(|| "peco is required: executable file not found in $PATH".into())
}

#[cfg(unix)]
fn candidates(dir: &Path) -> Vec<PathBuf> {
    vec![dir.join(CMD_PECO)]
}

#[cfg(not(unix))]
fn candidates(dir: &Path) -> Vec<PathBuf> {
    let exts = env::var("PATHEXT").unwrap_or_else(|_| ".com;.exe;.bat;.cmd".into());
    exts.split(';')
        .filter(|ext| !ext.is_empty())
        .map(|ext| dir.join(format!("{CMD_PECO}{ext}")))
        .collect()
}

#[cfg(unix)]
fn is_executable(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    file.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(file: &Path) -> bool {
    file.is_file()
}

/// pecoをinputを入力に実行し、選択された行を返します。
/// 選択がキャンセルされた場合は空を返します
pub fn select(peco: &Path, input: &[u8]) -> Result<Vec<u8>> {
    let mut child = Command::new(peco)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to run peco: {e}"))?;

    // 書き込み後にstdinを閉じ、入力の終わりをpecoに伝える
    if let Some(mut stdin) = child.stdin.take() {
        match stdin.write_all(input) {
            // 全て読み終える前にpecoが終了した場合は、終了コードで判断する
            Err(e) if e.kind() != ErrorKind::BrokenPipe => {
                return Err(format!("failed to run peco: {e}").into());
            }
            _ => {}
        }
    }

    let out = child
        .wait_with_output()
        .map_err(|e| format!("failed to run peco: {e}"))?;
    if !out.status.success() {
        // pecoはキャンセル時、何も出力せずに0以外で終了します
        let msg = String::from_utf8_lossy(&out.stderr);
        return match msg.trim() {
            "" => Ok(Vec::new()),
            msg => Err(format!("peco failed: {msg}").into()),
        };
    }

    let mut line = out.stdout;
    while line.last().is_some_and(|b| matches!(b, b'\r' | b'\n')) {
        line.pop();
    }
    Ok(line)
}

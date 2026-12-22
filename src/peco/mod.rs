use std::env;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::Result;

const CMD_PECO: &str = "peco";

/// Finds the peco executable. Returns an error if it is not available.
pub fn find() -> Result<PathBuf> {
    let path = env::var_os("PATH").unwrap_or_default();
    env::split_paths(&path)
        // Ignore relative paths to avoid running a file in the current directory by mistake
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

/// Runs peco with the given input and returns the selected line.
/// Returns an empty value if the selection was canceled.
pub fn select(peco: &Path, input: &[u8]) -> Result<Vec<u8>> {
    let mut child = Command::new(peco)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to run peco: {e}"))?;

    // Close stdin after writing to tell peco that the input has ended
    if let Some(mut stdin) = child.stdin.take() {
        match stdin.write_all(input) {
            // If peco exited before reading everything, rely on its exit code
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
        // When canceled, peco exits with a non-zero code without printing anything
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

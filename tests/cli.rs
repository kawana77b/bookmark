//! Checks the behavior of each command through the executable
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const SELECT_FIRST: &str = "head -n 1";
const CANCEL: &str = "exit 1";

struct Env {
    _tmp: tempfile::TempDir,
    root: PathBuf,
}

struct Output {
    stdout: String,
    stderr: String,
    code: i32,
}

impl Env {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        Self { _tmp: tmp, root }
    }

    fn initialized() -> Self {
        let env = Self::new();
        assert_eq!(env.run(&["init", "bash"]).code, 0);
        env
    }

    fn mkdir(&self, name: &str) -> PathBuf {
        let dir = self.root.join(name);
        fs::create_dir(&dir).unwrap();
        dir
    }

    fn command(&self, args: &[&str], dir: &Path, peco: &str) -> Command {
        let bin = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/bin");
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_bookmark"));
        cmd.args(args)
            .current_dir(dir)
            .env("PWD", dir)
            .env("HOME", &self.root)
            .env("XDG_CACHE_HOME", self.root.join("cache"))
            .env("PATH", format!("{bin}:{}", std::env::var("PATH").unwrap()))
            .env("FAKE_PECO", peco);
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        output(self.command(args, &self.root, CANCEL), "")
    }

    fn add(&self, dir: &Path) -> Output {
        output(self.command(&["add"], dir, CANCEL), "")
    }

    fn get(&self, peco: &str) -> Output {
        output(self.command(&["get"], &self.root, peco), "")
    }

    fn remove(&self, answer: &str) -> Output {
        output(self.command(&["remove"], &self.root, SELECT_FIRST), answer)
    }
}

fn output(mut cmd: Command, stdin: &str) -> Output {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Ignore write failures, since some commands exit without reading the input
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    let out = child.wait_with_output().unwrap();
    Output {
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
        code: out.status.code().unwrap(),
    }
}

#[test]
fn add_and_get() {
    let env = Env::initialized();
    // Trailing spaces are kept as part of the path
    let dir = env.mkdir("a b ");

    let out = env.add(&dir);
    assert_eq!(out.stdout, format!("bookmarked: {}\n", dir.display()));

    let out = env.add(&dir);
    assert_eq!(out.stderr, "Error: directory is already registered\n");
    assert_eq!(out.code, 1);

    let out = env.get(SELECT_FIRST);
    assert_eq!(out.stdout, format!("{}\n", dir.display()));
}

#[test]
fn add_keeps_symlink_path() {
    let env = Env::initialized();
    let link = env.root.join("link");
    std::os::unix::fs::symlink(env.mkdir("real"), &link).unwrap();

    let out = env.add(&link);
    assert_eq!(out.stdout, format!("bookmarked: {}\n", link.display()));
}

#[test]
fn get_without_selection() {
    let env = Env::initialized();
    assert_eq!(env.get(CANCEL).stderr, "Error: bookmark is empty\n");

    env.add(&env.mkdir("a"));
    let out = env.get(CANCEL);
    assert_eq!((out.stdout.as_str(), out.code), ("\n", 0));

    let out = env.get("echo broken >&2; exit 1");
    assert_eq!(out.stderr, "Error: peco failed: broken\n");
    assert_eq!((out.stdout.as_str(), out.code), ("", 1));
}

#[test]
fn refresh_removes_missing_directories() {
    let env = Env::initialized();
    let (a, bb) = (env.mkdir("a"), env.mkdir("bb"));
    env.add(&a);
    env.add(&bb);
    fs::remove_dir(&a).unwrap();

    let out = env.get(SELECT_FIRST);
    assert!(out.stderr.contains("directory is not available"));
    assert_eq!(out.code, 1);

    assert_eq!(
        env.run(&["refresh"]).stdout,
        "database has been refreshed\n"
    );
    assert_eq!(env.get("cat").stdout, format!("{}\n", bb.display()));
}

#[test]
fn remove_asks_for_confirmation() {
    let env = Env::initialized();
    env.add(&env.mkdir("a"));

    for answer in ["n\n", ""] {
        assert!(!env.remove(answer).stdout.contains("remove from database"));
        assert_eq!(env.get(SELECT_FIRST).code, 0);
    }
    assert!(env.remove("Y\n").stdout.ends_with("remove from database\n"));
    assert_eq!(env.get(SELECT_FIRST).stderr, "Error: bookmark is empty\n");
}

#[test]
fn requires_initialization() {
    let env = Env::new();
    let out = env.add(&env.root);
    assert!(out.stderr.contains("run 'bookmark init <shell>' first"));
    assert_eq!(out.code, 1);
}

#[test]
fn completion() {
    // The script does not depend on the database
    let env = Env::new();
    for (shell, want) in [
        ("bash", "complete -F _bookmark"),
        ("fish", "complete -c bookmark"),
        ("powershell", "Register-ArgumentCompleter"),
    ] {
        let out = env.run(&["completion", shell]);
        assert_eq!((out.stderr.as_str(), out.code), ("", 0), "{shell}");
        assert!(out.stdout.contains(want), "{shell}");
    }
}

#[test]
fn usage() {
    let env = Env::new();
    for args in [
        &["init"][..],
        &["init", "zsh"],
        &["completion"],
        &["completion", "zsh"],
        &["unknown"],
    ] {
        let out = env.run(args);
        assert_eq!((out.stdout.as_str(), out.code), ("", 1), "{args:?}");
    }
    for args in [&[][..], &["--help"], &["-v"], &["--version"]] {
        let out = env.run(args);
        assert_eq!((out.stderr.as_str(), out.code), ("", 0), "{args:?}");
        assert!(out.stdout.contains("bookmark"), "{args:?}");
    }
}

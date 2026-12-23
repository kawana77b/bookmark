//! Checks the behavior of each command through the executable
#![cfg(unix)]

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::process::{ioctl_tiocsctty, setsid};
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{Winsize, tcgetattr, tcsetwinsize};

// Keys typed in the list
const ENTER: &str = "\r";
const ESC: &str = "\x1b";
const CTRL_C: &str = "\x03";
const DOWN: &str = "\x1b[B";

// Output indicating that the list is shown or closed
const OPENED: &str = "\x1b[?1049h";
const PROMPT: &str = "QUERY> ";
const CLOSED: &str = "\x1b[?1049l";

struct Env {
    _tmp: tempfile::TempDir,
    root: PathBuf,
}

struct Output {
    stdout: String,
    stderr: String,
    /// Everything drawn while the list was shown
    list: String,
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

    fn command(&self, args: &[&str], dir: &Path) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_bookmark"));
        cmd.args(args)
            .current_dir(dir)
            .env("PWD", dir)
            .env("HOME", &self.root)
            .env("XDG_CACHE_HOME", self.root.join("cache"))
            .env("XDG_CONFIG_HOME", self.root.join("config"))
            .env_remove("NO_COLOR")
            .env("TERM", "xterm");
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        output(self.command(args, &self.root))
    }

    fn add(&self, dir: &Path) -> Output {
        output(self.command(&["add"], dir))
    }

    /// Types the keys in the list shown by `get`.
    fn get(&self, keys: &str) -> Output {
        interact(self.command(&["get"], &self.root), &[(PROMPT, keys)])
    }

    /// Selects the first directory and answers the confirmation.
    fn remove(&self, answer: &str) -> Output {
        interact(
            self.command(&["remove"], &self.root),
            &[(PROMPT, ENTER), (CLOSED, answer)],
        )
    }
}

fn output(mut cmd: Command) -> Output {
    let out = cmd.stdin(Stdio::null()).output().unwrap();
    Output {
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
        list: String::new(),
        code: out.status.code().unwrap(),
    }
}

/// Runs the command in a pseudo terminal, with stdout captured like `$(...)` in the shell.
/// Each step waits for the text to appear on the terminal and then types the keys.
fn interact(mut cmd: Command, steps: &[(&str, &str)]) -> Output {
    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
    grantpt(&master).unwrap();
    unlockpt(&master).unwrap();
    let name = ptsname(&master, Vec::new()).unwrap().into_bytes();
    let tty = File::options()
        .read(true)
        .write(true)
        .open(OsString::from_vec(name))
        .unwrap();
    let size = Winsize {
        ws_row: 24,
        ws_col: 80,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    tcsetwinsize(&tty, size).unwrap();
    let modes = tcgetattr(&tty).unwrap().local_modes;

    cmd.stdin(tty.try_clone().unwrap())
        .stdout(Stdio::piped())
        .stderr(tty.try_clone().unwrap());
    // SAFETY: only system calls are made between fork and exec
    unsafe {
        cmd.pre_exec(|| {
            setsid()?;
            ioctl_tiocsctty(std::io::stdin())?;
            Ok(())
        });
    }
    let child = cmd.spawn().unwrap();

    let mut master = File::from(master);
    let mut screen = String::new();
    for (text, keys) in steps {
        while !screen.contains(text) {
            screen += &read_screen(&mut master).unwrap_or_else(|| panic!("no {text:?}: {screen}"));
        }
        master.write_all(keys.as_bytes()).unwrap();
    }

    // Keep reading until the end, since the command blocks if the terminal is full
    drop(cmd);
    while !screen.contains(CLOSED) {
        screen += &read_screen(&mut master).unwrap_or_else(|| panic!("not closed: {screen}"));
    }
    let out = child.wait_with_output().unwrap();
    assert_eq!(tcgetattr(&tty).unwrap().local_modes, modes);
    drop(tty);
    while let Some(rest) = read_screen(&mut master) {
        screen += &rest;
    }

    // The remaining output is printed before the list is shown or after it is closed
    let (before, rest) = screen.split_once(OPENED).unwrap();
    let (list, after) = rest.split_once(CLOSED).unwrap();
    Output {
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: format!("{before}{after}").replace("\r\n", "\n"),
        list: list.into(),
        code: out.status.code().unwrap(),
    }
}

/// Returns `None` if the terminal has been closed. Panics if nothing is printed for a while.
fn read_screen(master: &mut File) -> Option<String> {
    let timeout = Timespec {
        tv_sec: 10,
        tv_nsec: 0,
    };
    let mut fds = [PollFd::new(master, PollFlags::IN)];
    assert_ne!(poll(&mut fds, Some(&timeout)).unwrap(), 0, "timed out");

    let mut buf = [0; 4096];
    match master.read(&mut buf) {
        Ok(n) if n > 0 => Some(String::from_utf8_lossy(&buf[..n]).into_owned()),
        _ => None,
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

    let out = env.get(ENTER);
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
fn get_filtered() {
    let env = Env::initialized();
    let dirs = ["foo", "bar1", "bar2"].map(|name| env.mkdir(name));
    for dir in &dirs {
        env.add(dir);
    }

    for (keys, want) in [
        (format!("BAR{ENTER}"), &dirs[1]),
        (format!("bar{DOWN}{ENTER}"), &dirs[2]),
    ] {
        let out = env.get(&keys);
        assert_eq!(out.stdout, format!("{}\n", want.display()), "{keys:?}");
    }
}

#[test]
fn get_without_selection() {
    let env = Env::initialized();
    assert_eq!(env.run(&["get"]).stderr, "Error: bookmark is empty\n");

    env.add(&env.mkdir("a"));
    for keys in [ESC, CTRL_C] {
        let out = env.get(keys);
        assert_eq!((out.stdout.as_str(), out.code), ("\n", 0), "{keys:?}");
    }

    let out = env.run(&["get"]);
    assert!(out.stderr.contains("an interactive terminal is required"));
    assert_eq!((out.stdout.as_str(), out.code), ("", 1));
}

#[test]
fn colors_from_config() {
    let env = Env::initialized();
    let dir = env.mkdir("a");
    env.add(&dir);
    let config = env.root.join("config/bookmark/config.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();

    fs::write(&config, "[picker]\nselected_bg = 208\n").unwrap();
    let out = env.get(ENTER);
    assert!(out.list.contains("\x1b[48;5;208m"), "{:?}", out.list);
    assert_eq!(out.stderr, "");

    let mut cmd = env.command(&["get"], &env.root);
    cmd.env("NO_COLOR", "1");
    let out = interact(cmd, &[(PROMPT, ENTER)]);
    assert!(out.list.contains("\x1b[7m/"), "{:?}", out.list);
    assert!(!out.list.contains("208"), "{:?}", out.list);

    // A mistake is reported, but a directory can still be selected
    fs::write(&config, "[picker]\nselected_bg = 'pink'\n").unwrap();
    let out = env.get(ENTER);
    assert!(
        out.stderr
            .starts_with("Warning: the config file is ignored: ")
    );
    assert!(out.stderr.contains("line 2"), "{}", out.stderr);
    assert!(out.list.contains("\x1b[7m/"), "{:?}", out.list);
    assert_eq!(out.stdout, format!("{}\n", dir.display()));
    assert_eq!(out.code, 0);
}

#[test]
fn refresh_removes_missing_directories() {
    let env = Env::initialized();
    let (a, bb) = (env.mkdir("a"), env.mkdir("bb"));
    env.add(&a);
    env.add(&bb);
    fs::remove_dir(&a).unwrap();

    let out = env.get(ENTER);
    assert!(out.stderr.contains("directory is not available"));
    assert_eq!(out.code, 1);

    assert_eq!(
        env.run(&["refresh"]).stdout,
        "database has been refreshed\n"
    );
    assert_eq!(env.get(ENTER).stdout, format!("{}\n", bb.display()));
}

#[test]
fn remove_asks_for_confirmation() {
    let env = Env::initialized();
    env.add(&env.mkdir("a"));

    // Ctrl+D ends the input without an answer
    for answer in ["n\n", "\x04"] {
        assert!(!env.remove(answer).stdout.contains("remove from database"));
        assert_eq!(env.get(ENTER).code, 0);
    }
    assert!(env.remove("Y\n").stdout.ends_with("remove from database\n"));
    assert_eq!(env.run(&["get"]).stderr, "Error: bookmark is empty\n");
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

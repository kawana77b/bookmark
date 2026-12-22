//! Checks that the shell functions move only to the selected directory
#![cfg(unix)]

use std::io::ErrorKind;
use std::process::Command;
use std::{env, fs};

fn check(shell: &str, script: &str) {
    match Command::new(shell).arg("--version").output() {
        Err(e) if e.kind() == ErrorKind::NotFound => {
            eprintln!("skipped: {shell} is not installed");
            return;
        }
        result => assert!(result.unwrap().status.success()),
    }

    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let [home, start, target] = ["home", "start", "a b"].map(|name| root.join(name));
    for dir in [&home, &start, &target] {
        fs::create_dir(dir).unwrap();
    }
    let bin = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/bin");
    let path = format!("{bin}:{}", env::var("PATH").unwrap());

    for (name, fake, want) in [
        ("selected", r#"echo "$TARGET""#, &target),
        ("canceled", "echo", &start),
        ("failed", "exit 1", &start),
    ] {
        let out = Command::new(shell)
            .arg("-c")
            .arg(format!("{script}\n__bm\npwd\n"))
            .current_dir(&start)
            .env("HOME", &home)
            .env("TARGET", &target)
            .env("FAKE_BOOKMARK", fake)
            .env("PATH", &path)
            .output()
            .unwrap();
        assert!(out.status.success(), "{name}: {out:?}");
        let moved = String::from_utf8(out.stdout).unwrap();
        assert_eq!(moved.trim(), want.to_str().unwrap(), "{name}");
    }
}

#[test]
fn bash() {
    check("bash", include_str!("../template/bash.sh"));
}

#[test]
fn fish() {
    check("fish", include_str!("../template/fish.fish"));
}

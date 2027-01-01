//! Clippy, with the config that ships in `clippy/`, rejects locks taken outside this crate.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

/// The text between every `before` and the next `after`.
fn between<'text>(text: &'text str, before: &str, after: char) -> BTreeSet<&'text str> {
    text.split(before)
        .skip(1)
        .filter_map(|rest| rest.split(after).next())
        .collect()
}

#[test]
fn clippy_rejects_every_lock_of_the_shipped_config() {
    let config_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("clippy");
    let config = std::fs::read_to_string(config_dir.join("clippy.toml")).unwrap();
    let listed = between(&config, "path = \"", '"');
    for lock in [
        "std::sync::Mutex",
        "std::sync::RwLock",
        "parking_lot::Mutex",
        "parking_lot::RwLock",
    ] {
        assert!(listed.contains(lock), "the config does not list {lock}");
    }

    // A build folder of its own, so that the config does not touch the normal one.
    let output = Command::new(env!("CARGO"))
        .args(["clippy", "--locked", "--package", "lockstep"])
        .args(["--example", "outside_locks", "--message-format", "short"])
        .env("CLIPPY_CONF_DIR", &config_dir)
        .env("CARGO_TARGET_DIR", env!("CARGO_TARGET_TMPDIR"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let messages = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "clippy did not run:\n{messages}");

    let in_fixture: Vec<&str> = messages
        .lines()
        .filter(|line| line.contains("outside_locks.rs:"))
        .collect();
    let in_fixture = in_fixture.join("\n");
    let rejected = between(&in_fixture, "use of a disallowed type `", '`');
    assert_eq!(rejected, listed, "clippy said:\n{messages}");
}

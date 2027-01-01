//! Throwaway git repositories and cargo workspaces for the tests of `git-changed-paths`,
//! `cargo-changed-packages` and `scoped-check`. A dev-dependency only: every function panics when
//! a step fails, which is what a test wants.
#![deny(missing_docs)]

use std::fs;
use std::path::Path;
use std::process::Command;

/// Writes `text` to `root/rel` and creates the directories above it.
pub fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().expect("a file path has a parent")).expect("create directory");
    fs::write(path, text).expect("write file");
}

/// Runs git in `dir` without the host's git config and returns its trimmed standard output.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).expect("git prints UTF-8");
    text.trim().to_owned()
}

/// Makes `dir` a git repository on the branch `main` that can commit without the host's config.
pub fn init_repo(dir: &Path) {
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["config", "user.name", "Test"]);
    git(dir, &["config", "user.email", "test@example.com"]);
    git(dir, &["config", "commit.gpgsign", "false"]);
}

/// Commits everything in the work tree.
pub fn commit_all(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", message]);
}

/// The manifest of a package `name`; `dependencies` is the text of that table.
pub fn manifest(name: &str, dependencies: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{dependencies}"
    )
}

/// Writes a cargo workspace with a root `README.md` and three empty libraries: `a` depends on `b`,
/// `c` is unrelated. There is no lock file yet; see [`generate_lockfile`].
pub fn workspace(root: &Path) {
    write(
        root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"a\", \"b\", \"c\"]\nresolver = \"2\"\n",
    );
    for (name, dependencies) in [("a", "b = { path = \"../b\" }\n"), ("b", ""), ("c", "")] {
        write(
            root,
            &format!("{name}/Cargo.toml"),
            &manifest(name, dependencies),
        );
        write(root, &format!("{name}/src/lib.rs"), "");
    }
    write(root, "README.md", "# fixture\n");
}

/// Writes the `Cargo.lock` of the workspace, so that later cargo runs leave the tree clean.
pub fn generate_lockfile(root: &Path) {
    let status = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["generate-lockfile", "--offline"])
        .current_dir(root)
        .status()
        .expect("cargo runs");
    assert!(status.success(), "cargo generate-lockfile");
}

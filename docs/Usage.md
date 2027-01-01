---
title: Usage
tags:
  - rust-crates
  - guide
---

# Usage

The workspace is a set of libraries and a few command-line tools. There is nothing to install
as a whole; a consumer picks the crates it needs.

## Depending on a crate

A crate that has been released to crates.io is a normal dependency, for example:

```toml
[dependencies]
fs-kit = "0.1"
```

A crate that says `publish = false`, or that has not been released yet, is taken by git
revision or by path. The `owner-listener` README gives the git form:

```toml
owner-listener = { git = "https://github.com/pyrlyn/rust-crates", rev = "<commit>" }
```

Which crates are releasable and which have release tags is listed in [[Overview#Current state]]
and [[Modules]]. Check each crate's license before depending on it: the workspace default is
`GPL-3.0-or-later`, and several crates use a different license (stated in every module note).

Optional functionality is behind Cargo features, listed in the "Features" section of each
module note. For example, [[llm-http]] without its HTTP client, keyring and SSE dependencies:

```toml
llm-http = { version = "0.1", default-features = false }
```

## Library examples

Each module note lists the entry points of its crate, and each crate README has a short
example. A few, copied from the crate READMEs:

Replace a file atomically ([[atomic-replace]]):

```rust
atomic_replace::write("state.json", b"{}\n")?;
```

Resolve an application's directories ([[app-home]]):

```rust
let home = app_home::app_home("AULO_HOME", ".aulo");   // $AULO_HOME, else ~/.aulo
let cfg = app_home::config_home().map(|d| d.join("runa")); // $XDG_CONFIG_HOME, else ~/.config
```

List the paths a working tree changed ([[git-changed-paths]]):

```rust
use git_changed_paths::changed_paths;

let changed = changed_paths(std::path::Path::new("."), "origin/main")?;
for path in &changed.paths {
    println!("{}", path.display());
}
```

Rate a shell command line ([[shell-classify]]):

```rust
use shell_classify::{classify, segments, Risk};

assert_eq!(classify("git status && git diff --stat"), Risk::ReadOnly);
assert_eq!(classify("rm -rf build"), Risk::Destructive);
assert_eq!(segments("cd x && ls").commands, ["cd x", "ls"]);
```

Strip terminal escapes from untrusted text ([[text-sanitize]]):

```rust
use text_sanitize::sanitize;
assert_eq!(sanitize("\u{1b}]0;pwned\u{7}ok\u{202e}!"), "ok!");
```

## Command-line tools

Four command-line tools are built here. From a checkout, `cargo install --path <crate dir>`
installs one.

### scoped-check

Runs only the check commands a change touches. Configuration is `scoped-check.toml` at the
repository top level.

```bash
scoped-check plan   # what would run, and why
scoped-check run    # run it
```

```toml
base = "origin/main"

[[gate]]
name = "fmt"
paths = ["**/*.rs"]
run = "cargo fmt --all -- --check"

[[gate]]
name = "test"
paths = ["**/*.rs", "tests/**"]
run = "cargo nextest run {packages} {nextest_filter}"
```

Flags, placeholders and exit codes are in [[scoped-check]].

### target-prune

Keeps the last N build runs in a Cargo `target/` directory. It is a dry run unless `--apply`
is given, and it works on Linux and macOS only.

```bash
target-prune prune path/to/target -v        # dry run, list every path
target-prune prune --keep 3 --apply PATH    # delete for real
target-prune run --keep 2 --apply -- cargo build      # build, then prune ./target
target-prune snapshot target                # JSON per profile
```

Options are in [[target-prune]].

### sccache-r2

Wires sccache to a Cloudflare R2 bucket from environment variables.

```bash
eval "$(sccache-r2 shell)"   # export the sccache environment in a shell
sccache-r2 github            # in GitHub Actions: write $GITHUB_ENV and $GITHUB_OUTPUT
sccache-r2 check             # restart the sccache server against the bucket, print stats
```

The input variables are in [[sccache-r2]]. `sccache-r2 env` prints the credentials, so its
output must be redirected, never logged.

### cargo plugwright

Builds, inspects and calls plugins. See [[plugwright]].

```bash
cargo install --path rust/plugwright/crates/cargo-plugwright
cargo plugwright doctor
cargo plugwright call hello-isolated greet world
cargo plugwright lib my-crate             # a shared library from any library crate
cargo plugwright wasm my-crate            # my_crate.wasm
```

`build`, `list`, `call`, `methods`, `gc` and `doctor` read a `plugwright.toml`, searched for
upwards from the current directory unless `--manifest PATH` is given. `lib`, `wasm` and
`plugin` take a crate of the surrounding cargo workspace and need no manifest.

## Configuration files the crates read

| File | Read by | Purpose |
| --- | --- | --- |
| `scoped-check.toml` | [[scoped-check]], [[path-gates]] | Gates, their globs and commands. |
| `plugwright.toml`, `plugwright.lock` | [[plugwright]] | Plugin manifest and lockfile. |
| `plugin.toml` | [[wasm-plugin-host]], `plugwright-packages` | Manifest of an installed plugin package; parsed by the application's own `Manifest` type. |
| `.mcp.json`, `~/.claude.json` | [[mcp-client-host]] | Declared MCP servers. |
| `<dir>/*/SKILL.md` | [[agent-ext]] | Skills with YAML frontmatter. |
| `.po` catalogs | [[gettext-catalog]] | Translations, passed in as strings by the application. |

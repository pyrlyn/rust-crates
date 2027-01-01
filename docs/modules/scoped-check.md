---
title: scoped-check
tags:
  - rust-crates
  - module
---

# scoped-check

Binary that runs only the check commands a change touches. It computes the changed paths against a base ref ([[git-changed-paths]]), maps them to gates by glob ([[path-gates]]) and narrows each gate's command to the affected cargo packages ([[cargo-changed-packages]]).

| | |
| --- | --- |
| Path | [`rust/scoped-check`](../../rust/scoped-check) |
| Kind | binary (`scoped-check`) |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.91 |
| License | MIT |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `scoped-check plan [--base REF] [--config PATH] [--all] [--json]`: print what would run and why.
- `scoped-check run [--base REF] [--config PATH] [--all] [--keep-going]`: run the selected gates in config order.
- Shared flags: `--fallback-all`, `--no-cache`, `-v/--verbose`.
- Config: `scoped-check.toml` at the repository top level, with `base`, `unmatched`, `workspace`, `fallback` and `[[gate]]` entries (`name`, `paths`, `always`, `run`).
- Placeholders in `run`: `{packages}`, `{nextest_filter}`, `{changed}`.

## Behavior and limits

- Exit codes: 0 success; the first failing gate's code (1 when it has none); 2 config or usage error; 3 planning error (git, base ref, merge base, `cargo metadata`).
- A planning error is an error, not a silent widening to all gates, unless `--fallback-all` or `fallback = "all"` is set.
- A gate without `paths` and `always = true` is reported as a warning on stderr: no change can select it.
- With `unmatched = "ignore"` the dropped paths are shown by `plan` and `run`, and are `ignored` in `plan --json`.
- The `cargo metadata` JSON is cached in `$SCOPED_CHECK_CACHE_DIR`, else `$XDG_CACHE_HOME/scoped-check`, else `~/.cache/scoped-check`.
- `scripts/bench.sh` compares `run --all` with `run` on the current change.

## Dependencies

- Workspace crates it depends on: [[cargo-changed-packages]], [[git-changed-paths]], [[path-gates]].
- Workspace crates that depend on it: none.
- Third-party crates: `anyhow`, `clap`, `serde`, `serde_json`, `shlex`, `toml`.

## Source and tests

- [`src/`](../../rust/scoped-check/src): `config.rs`, `main.rs`, `plan.rs`, `quote.rs`.
- [`tests/`](../../rust/scoped-check/tests): integration tests.
- Crate README: [`rust/scoped-check/README.md`](../../rust/scoped-check/README.md).
- Changelog: [`rust/scoped-check/CHANGELOG.md`](../../rust/scoped-check/CHANGELOG.md).

Back to [[Modules]].

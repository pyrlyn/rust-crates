---
title: target-prune
tags:
  - rust-crates
  - module
---

# target-prune

Binary that keeps a Cargo `target/` directory from growing: it keeps the artifacts of the last N build runs plus everything they transitively depend on and deletes the rest. It is a dry run unless `--apply` is given.

| | |
| --- | --- |
| Path | [`rust/target-prune`](../../rust/target-prune) |
| Kind | binary (`target-prune`) |
| Version | 0.2.0 |
| Edition | 2021 |
| Minimum Rust | 1.89 |
| License | GPL-3.0-or-later (workspace default) |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `target-prune prune [ROOTS...]`: plan (or with `--apply`, perform) the cleanup of every profile directory under the roots.
- `target-prune run -- <command>`: record a build start in `<target>/.target-prune-runs`, run the command, and prune only if it exited 0. `CARGO_TARGET_DIR` is honored.
- `target-prune snapshot <target>`: JSON per profile directory.
- Options: `--keep N` (default 2), `--gap SECONDS` (default 60), `--apply`, `-v`, `--max-size`, `--max-total-size`, `--no-incremental-cleanup`.

## Behavior and limits

- Units come from `.fingerprint/<name>-<hash>/`; the dependency graph is read from the fingerprint JSON files. If a kept unit has a dependency that maps to no unit, that profile directory is left untouched.
- A profile directory whose `.cargo-lock` is held is skipped.
- Unix only (Linux, macOS): on Windows the binary builds but exits with an error.
- Benchmark notes are in [bench/RESULTS.md](../../rust/target-prune/bench/RESULTS.md). The background research for build-directory pruning is [[/research|research.md]] at the repository root.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `clap`, `libc`, `serde_json`.

## Source and tests

- [`src/`](../../rust/target-prune/src): `app.rs`, `main.rs`, `tests.rs`.
- Crate README: [`rust/target-prune/README.md`](../../rust/target-prune/README.md).

Back to [[Modules]].

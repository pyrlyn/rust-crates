---
title: crates-test-support
tags:
  - rust-crates
  - module
---

# crates-test-support

Throwaway git repositories and cargo workspaces for the tests of [[git-changed-paths]], [[cargo-changed-packages]] and [[scoped-check]]. A dev-dependency only.

| | |
| --- | --- |
| Path | [`rust/crates-test-support`](../../rust/crates-test-support) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.85 |
| License | MIT |
| Publishing | `publish = false`: not released to crates.io |

## Entry points

- `write`, `git`, `init_repo`, `commit_all`: files and commits; the host's git config stays out.
- `workspace`, `manifest`, `generate_lockfile`: a cargo workspace where `a` depends on `b` and `c` is unrelated.

## Behavior and limits

- Every function panics when a step fails.
- The crates use it by path and without a version, so `cargo publish` drops it from their manifests.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: [[cargo-changed-packages]], [[git-changed-paths]], [[scoped-check]] (tests only).
- Third-party crates: none.

## Source and tests

- [`src/`](../../rust/crates-test-support/src): `lib.rs`.
- Tests: the ones of the crates that use it.
- Crate README: [`rust/crates-test-support/README.md`](../../rust/crates-test-support/README.md).

Back to [[Modules]].

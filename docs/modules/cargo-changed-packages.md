---
title: cargo-changed-packages
tags:
  - rust-crates
  - module
---

# cargo-changed-packages

Computes the workspace packages a set of changed paths affects, including reverse dependencies. It is built on `guppy` and `determinator`; the package graph comes from `cargo metadata` run in the workspace root.

| | |
| --- | --- |
| Path | [`rust/cargo-changed-packages`](../../rust/cargo-changed-packages) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.91 |
| License | MIT |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `affected(workspace_root, changed)`: one-shot call returning `Affected`.
- `Affected::nextest_filter()`: a `cargo nextest` filter expression for the affected packages.
- `Resolver`: for several calls on one workspace; runs `cargo metadata` lazily and once, with `cargo(program)`, `cache_dir(dir)`, `cache_status()` and `affected(changed)`.
- `CacheStatus`: `Hit`, `Miss`, `MissNotStored` or `Disabled`.

## Behavior and limits

- A change to `Cargo.toml`, `Cargo.lock`, `.cargo/config*`, `rust-toolchain*` or `build.rs` returns `all: true`.
- A workspace root that cannot be resolved on disk is `Error::Unresolved`, and cargo is not run for a missing one.
- The metadata cache key hashes `Cargo.lock`, every `Cargo.toml` under the root, `.cargo/config*`, `rust-toolchain*` and `cargo --version`.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: [[scoped-check]].
- Third-party crates: `determinator`, `guppy`, `thiserror`.

## Source and tests

- [`src/`](../../rust/cargo-changed-packages/src): `cache.rs`, `lib.rs`.
- [`tests/`](../../rust/cargo-changed-packages/tests): integration tests.
- Crate README: [`rust/cargo-changed-packages/README.md`](../../rust/cargo-changed-packages/README.md).
- Changelog: [`rust/cargo-changed-packages/CHANGELOG.md`](../../rust/cargo-changed-packages/CHANGELOG.md).

Back to [[Modules]].

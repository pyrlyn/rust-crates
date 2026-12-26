---
title: cargo-profile-check
tags:
  - rust-crates
  - module
---

# cargo-profile-check

Checks that the `[profile.*]` sections of Cargo manifests match a shared profile template and prints one plain-text line per difference.

| | |
| --- | --- |
| Path | [`rust/cargo-profile-check`](../../rust/cargo-profile-check) |
| Kind | binary (`cargo-profile-check`) with a library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.91 |
| License | MIT |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `cargo profile-check [PATHS] [--workspace DIR] [--exclude DIR] [--template FILE] [--format json]`: check manifests; with no path the current directory is walked.
- `cargo profile-check --print-template`: print the bundled template, [`templates/profile-template.toml`](../../rust/cargo-profile-check/templates/profile-template.toml).

## Behavior and limits

- Profiles are resolved as Cargo does, `inherits` chains included; only `package."*"` overrides are compared.
- `ADD` and `REMOVE` lines are ordered by manifest, then section, then key. A `[profile]` in a workspace member gets a `WARN` line, because Cargo ignores it.
- Exit codes: 0 no differences, 1 differences, 2 usage, read or parse error.
- Nothing in this repository runs it by default.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `clap`, `serde_json`, `toml`.

## Source and tests

- [`src/`](../../rust/cargo-profile-check/src): `lib.rs`, `main.rs`.
- [`tests/`](../../rust/cargo-profile-check/tests): integration tests and fixtures.
- Crate README: [`rust/cargo-profile-check/README.md`](../../rust/cargo-profile-check/README.md).

Back to [[Modules]].

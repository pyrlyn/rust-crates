---
title: abi-drift
tags:
  - rust-crates
  - module
---

# abi-drift

Drift tests for generated bindings. A test regenerates a C header with cbindgen, a C# file with csbindgen or any other generated text, compares it with the committed copy and fails with a unified diff. With the bless switch on, the test rewrites the committed copy instead.

| | |
| --- | --- |
| Path | [`rust/abi-drift`](../../rust/abi-drift) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2021 |
| Minimum Rust | 1.86 |
| License | MIT OR Apache-2.0 |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Drift::new(dir)`: builder with `bless(on)`, `bless_from_env(var)`, `regenerate_with(hint)` and `check(relative, rendered)`, which returns an `Outcome`.
- `cbindgen_header(dir, config, source)`: render a header (feature `cbindgen`).
- `csbindgen_file(builder, scratch_path)`: render a C# file (feature `csbindgen`).

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `cbindgen` | yes | `dep:cbindgen` |
| `csbindgen` | yes | `dep:csbindgen` |

## Behavior and limits

- Line endings compare as LF. A missing committed file reads as empty.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `cbindgen`, `csbindgen`, `similar`, `thiserror`.

## Source and tests

- [`src/`](../../rust/abi-drift/src): `lib.rs`.
- [`tests/`](../../rust/abi-drift/tests): integration tests.
- Crate README: [`rust/abi-drift/README.md`](../../rust/abi-drift/README.md).
- Changelog: [`rust/abi-drift/CHANGELOG.md`](../../rust/abi-drift/CHANGELOG.md).

Back to [[Modules]].

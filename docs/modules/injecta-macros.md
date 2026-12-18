---
title: injecta-macros
tags:
  - rust-crates
  - module
---

# injecta-macros

The procedural macros behind [[injecta]]: `container!`, `#[derive(Injectable)]` and `#[injectable]`. Depend on `injecta`, whose default `macros` feature re-exports them.

| | |
| --- | --- |
| Path | [`rust/injecta-macros`](../../rust/injecta-macros) |
| Kind | procedural macro library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.86 |
| License | GPL-3.0-or-later (workspace default) |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `container!` (`src/container.rs`).
- `#[derive(Injectable)]` with the `#[inject]` attribute (`src/derive.rs`).
- `#[injectable]` (`src/injectable.rs`).
- Shared code: dependency bounds and depth constants in `src/deps.rs`, naming in `src/naming.rs`.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates used only in tests: [[injecta]].
- Workspace crates that depend on it: [[injecta]].
- Third-party crates: `proc-macro2`, `quote`, `syn`.

## Source and tests

- [`src/`](../../rust/injecta-macros/src): `container.rs`, `deps.rs`, `derive.rs`, `injectable.rs`, `lib.rs`, `naming.rs`.
- Crate README: [`rust/injecta-macros/README.md`](../../rust/injecta-macros/README.md).

Back to [[Modules]].

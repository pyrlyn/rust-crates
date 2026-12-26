---
title: injecta
tags:
  - rust-crates
  - module
---

# injecta

Compile-time dependency injection: one `container!` declaration, `#[derive(Injectable)]` on the types, and `resolve`. A missing provider, a dependency cycle or a singleton that captures a scoped value is a compile error.

| | |
| --- | --- |
| Path | [`rust/injecta`](../../rust/injecta) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.86 |
| License | GPL-3.0-or-later (workspace default) |
| Publishing | releasable (no `publish = false`) |

## Entry points

- Macros (feature `macros`, from [[injecta-macros]]): `container!`, `#[derive(Injectable)]`, `#[injectable]`.
- Traits: `Resolve` (`resolve`, `get`), `Provide<T>`, `ProvideRef<T>`, `Injectable<C>`, `Override<T>`, `Container`, `Storage`, `Hooks`.
- Storage: `ThreadSafe`, `SingleThread`, `DefaultStorage`, `SingletonCell`.
- Hooks: `NoHooks`, and `TracingHooks` behind feature `tracing`.
- `MAX_DEPTH` is 64.

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `std` | yes | no extra dependencies |
| `macros` | yes | `dep:injecta-macros` |
| `tracing` | no | `dep:tracing` |

## Behavior and limits

- Lifetimes in a container: `instance` (passed to the constructor), `singleton` (created once, on first use), `transient` (created on every resolve) and, inside a `scope` block, `scoped`.
- `GUIDE.md` is the crate-level rustdoc (`include_str!`), so its examples run as doctests; `tests/docs.rs` derives `llms.txt` and `llms-full.txt` from it. Those files are compared byte for byte and stay plain Markdown.
- Compile errors are pinned by trybuild tests in `tests/ui/`.
- Measurements are in [[performance]]. Benchmarks live in `bench/`, a separate workspace with its own `Cargo.lock`.
- A Swift counterpart lives in the same repository: [[injecta-swift]].

## Dependencies

- Workspace crates it depends on: [[injecta-macros]].
- Workspace crates that depend on it: none.
- Third-party crates: `tracing`.

## Source and tests

- [`src/`](../../rust/injecta/src): `hooks.rs`, `info.rs`, `lib.rs`, `provide.rs`, `storage.rs`.
- [`tests/`](../../rust/injecta/tests): integration tests.
- [`examples/`](../../rust/injecta/examples): runnable examples.
- Crate README: [`rust/injecta/README.md`](../../rust/injecta/README.md).

Back to [[Modules]].

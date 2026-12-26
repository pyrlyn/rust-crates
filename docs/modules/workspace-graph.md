---
title: workspace-graph
tags:
  - rust-crates
  - module
---

# workspace-graph

Loads a Cargo workspace's direct dependency graph and asserts rules over it in tests, so the dependency direction of an architecture cannot drift from the `Cargo.toml` files.

| | |
| --- | --- |
| Path | [`rust/workspace-graph`](../../rust/workspace-graph) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | MIT |
| Publishing | `publish = false`: not released to crates.io |

## Entry points

- `Graph::load(dir, kinds)`: runs `cargo metadata --no-deps` and keeps the declared dependencies of the chosen `Kind`s (`Normal`, `Dev`, `Build`), external packages included.
- `Graph::workspace_only()`: edges between members only.
- Rules, each as `check_*` (returns `Violations`) and `assert_*` (panics): `only_dependents`, `forbidden`, `exact`, `layers`.
- `Graph` implements `FromIterator`, so a test can build a synthetic graph.

## Behavior and limits

- Optional dependencies always count.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `cargo_metadata`, `thiserror`.

## Source and tests

- [`src/`](../../rust/workspace-graph/src): `lib.rs`.
- [`tests/`](../../rust/workspace-graph/tests): integration tests.
- Crate README: [`rust/workspace-graph/README.md`](../../rust/workspace-graph/README.md).

Back to [[Modules]].

---
title: path-gates
tags:
  - rust-crates
  - module
---

# path-gates

Maps changed paths to named gates by glob rules from a TOML config. A path that no gate claims selects every gate by default, so a forgotten rule runs too much instead of too little.

| | |
| --- | --- |
| Path | [`rust/path-gates`](../../rust/path-gates) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.88 |
| License | MIT |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Rules::from_toml(text)` and `Rules::new(specs, unmatched)`: build the rules.
- `Rules::select(paths)`: returns a `Selection` (`gates`, and `all` when an unclaimed path selected everything).
- `Rules::unselectable()`: names of the gates without `paths` and `always`, which no change selects; the host reports them.
- `GateSpec`: one `[[gate]]` entry (`name`, `paths`, `always`).
- `Unmatched`: `All` (default) or `Ignore`.

## Behavior and limits

- Unknown keys in the config are ignored, which lets a host tool such as [[scoped-check]] keep its own keys (`run`, `base`) in the same file.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: [[scoped-check]].
- Third-party crates: `globset`, `serde`, `thiserror`, `toml`.

## Source and tests

- [`src/`](../../rust/path-gates/src): `lib.rs`.
- [`tests/`](../../rust/path-gates/tests): integration tests.
- Crate README: [`rust/path-gates/README.md`](../../rust/path-gates/README.md).
- Changelog: [`rust/path-gates/CHANGELOG.md`](../../rust/path-gates/CHANGELOG.md).

Back to [[Modules]].

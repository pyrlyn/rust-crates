---
title: shell-classify
tags:
  - rust-crates
  - module
---

# shell-classify

Rates a bash command line before anything runs it, using tree-sitter-bash.

| | |
| --- | --- |
| Path | [`rust/shell-classify`](../../rust/shell-classify) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `classify(line)`: the riskiest thing the line can do, as `Risk` (`ReadOnly`, `Write`, `Exec`, `Destructive`). A line that does not parse is `Exec`.
- `segments(line)`: every simple command the line runs, plus an `opaque` flag set when the split cannot vouch for the whole line.

## Behavior and limits

- Wrappers such as `nohup` and `timeout 5` and the script of `sh -c '...'` are looked through, so a rule sees the command they hide.
- `env -S` and `env --split-string` run a string the split does not read, so in every spelling the line is opaque and at least `Exec`. The same goes for any `env` option the crate does not know.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `tree-sitter`, `tree-sitter-bash`.

## Source and tests

- [`src/`](../../rust/shell-classify/src): `lib.rs`.
- [`tests/`](../../rust/shell-classify/tests): integration tests.
- Crate README: [`rust/shell-classify/README.md`](../../rust/shell-classify/README.md).
- Changelog: [`rust/shell-classify/CHANGELOG.md`](../../rust/shell-classify/CHANGELOG.md).

Back to [[Modules]].

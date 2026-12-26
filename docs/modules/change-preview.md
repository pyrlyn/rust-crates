---
title: change-preview
tags:
  - rust-crates
  - module
---

# change-preview

Renders what a command would change before it changes anything: a unified diff or `--stat` line per edited file, one line per removal with size and file count, and a totals line. The crate doc says it exists so rtok and ketch share one dry-run format.

| | |
| --- | --- |
| Path | [`rust/change-preview`](../../rust/change-preview) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2021 |
| Minimum Rust | 1.86 |
| License | GPL-3.0-or-later (workspace default) |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Preview`: collect changes with `edit(path, before, after)` and `remove(path, bytes, files)`; `render(Mode)` returns the text, `totals()` the numbers, `is_empty()` whether anything was recorded. `Preview` serializes with serde for `--json` output.
- `Mode`: full diff or `Stat`.
- `paint(text)`: colors the text for stdout; plain when stdout is not a terminal or `NO_COLOR` is set.
- `unified_diff`, `human_bytes`, `group`: the building blocks.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `owo-colors`, `serde`, `similar`.

## Source and tests

- [`src/`](../../rust/change-preview/src): `lib.rs`.
- Crate README: [`rust/change-preview/README.md`](../../rust/change-preview/README.md).
- Changelog: [`rust/change-preview/CHANGELOG.md`](../../rust/change-preview/CHANGELOG.md).

Back to [[Modules]].

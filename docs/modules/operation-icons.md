---
title: operation-icons
tags:
  - rust-crates
  - module
---

# operation-icons

Emoji icons for the verb of a status line, and the fixed-width gutter that keeps lines with and without an icon aligned.

| | |
| --- | --- |
| Path | [`rust/operation-icons`](../../rust/operation-icons) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2021 |
| Minimum Rust | 1.86 |
| License | GPL-3.0-or-later (workspace default) |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `icon(verb)`: the icon for a known verb, `None` otherwise.
- `icon_in(rows, verb)`: the same over a caller's own rows.
- `gutter(icon)`: the icon padded to `ICON_WIDTH` columns plus one space; `gutter(None)` is that many blanks.
- `OPERATION_ICONS`, `ICON_WIDTH`, `padding`.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `unicode-width`.

## Source and tests

- [`src/`](../../rust/operation-icons/src): `lib.rs`.
- Crate README: [`rust/operation-icons/README.md`](../../rust/operation-icons/README.md).
- Changelog: [`rust/operation-icons/CHANGELOG.md`](../../rust/operation-icons/CHANGELOG.md).

Back to [[Modules]].

---
title: fs-kit
tags:
  - rust-crates
  - module
---

# fs-kit

One entry point for file and directory work: path identity without the Windows `\\?\` prefix, atomic writes, tree usage, tree copy and removal, and sibling backups.

| | |
| --- | --- |
| Path | [`rust/fs-kit`](../../rust/fs-kit) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2021 |
| Minimum Rust | 1.86 |
| License | GPL-3.0-or-later (workspace default) |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `path`: `canon`, `canonicalize`, `simplified`, `same_path`, `same_file`, `path_starts_with`, `path_ends_with`, `strip_prefix`, `normalize` (lexical join), `clean` (lexical `.`/`..` folding), `is_unwalkable_root`.
- `write`: `atomic`, `if_changed`, `Options` (same knobs as [[atomic-replace]]), `sync_dir`.
- `read`: `text_or_empty`, `bytes_if_exists`; a missing file is not an error.
- `tree`: `usage`, `usage_until`, `copy_tree`, `copy_tree_with`, `remove_any`, and `clone_tree` behind feature `clone`.
- `backup`: `backup`, `backup_at` (`<name>.bak-<unix-seconds>` beside a file).
- `split(err)` and `raw_os_error(err)`: reach the original error behind the path-naming `io::Error` every function returns.

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `clone` | no | `dep:reflink-copy` |

## Behavior and limits

- fs-kit does not depend on [[atomic-replace]] or [[file-backup]]; its `write` and `backup` modules carry their own implementation of the same behavior.
- It is listed in `[workspace.dependencies]` and used by `plugwright-build` (see [[plugwright]]).

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: [[plugwright]] (`plugwright-build`).
- Third-party crates: `dunce`, `reflink-copy`.

## Source and tests

- [`src/`](../../rust/fs-kit/src): `backup.rs`, `lib.rs`, `path.rs`, `read.rs`, `tree.rs`, `write.rs`.
- Crate README: [`rust/fs-kit/README.md`](../../rust/fs-kit/README.md).
- Changelog: [`rust/fs-kit/CHANGELOG.md`](../../rust/fs-kit/CHANGELOG.md).

Back to [[Modules]].

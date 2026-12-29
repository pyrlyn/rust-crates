---
title: atomic-replace
tags:
  - rust-crates
  - module
---

# atomic-replace

Replaces a file so that a reader sees either the old bytes or the new ones. The new content goes to a sibling temp file that is renamed over the target.

| | |
| --- | --- |
| Path | [`rust/atomic-replace`](../../rust/atomic-replace) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2021 |
| Minimum Rust | 1.86 |
| License | GPL-3.0-or-later (workspace default) |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `write(path, bytes)`: replace with the default options.
- `Options`: builder with `durable` (fsync the file and its directory, on by default), `preserve_permissions`, `follow_symlinks`, `create_parent` and `mode`; `Options::write` and `Options::write_with(path, fill)` do the replace.
- `sync_dir(dir)`: fsync a directory.

## Behavior and limits

- An existing target's permissions, setuid and setgid included, are copied to the temp file before it is filled and once more after; on Windows the target's read-only bit is cleared instead. A symlinked target keeps its link. Every failed step removes the temp file.
- The crate has no runtime dependencies.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: none.

## Source and tests

- [`src/`](../../rust/atomic-replace/src): `lib.rs`.
- Crate README: [`rust/atomic-replace/README.md`](../../rust/atomic-replace/README.md).

Back to [[Modules]].

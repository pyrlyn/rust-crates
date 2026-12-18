---
title: file-backup
tags:
  - rust-crates
  - module
---

# file-backup

Copies a file to `<name>.bak-<unix-seconds>` before it is replaced. The README names `ketch config reset` and rtok's agent host setup as its users.

| | |
| --- | --- |
| Path | [`rust/file-backup`](../../rust/file-backup) |
| Kind | library |
| Version | 0.2.0 |
| Edition | 2021 |
| Minimum Rust | 1.86 |
| License | GPL-3.0-or-later (workspace default) |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `backup(path)` and `backup_at(path, ts)`: copy beside the file. A missing file, or a sibling `.bak-*` that already holds the same bytes, returns `Ok(None)`.
- `Folder { name, keep }`: copy into `<parent>/<name>/` instead (`DEFAULT_FOLDER` is `_backup`), with `backup`, `backup_at`, `prune` (keep the newest `keep` generations, `0` keeps all) and `stale` (list what a lower cap would delete).

## Behavior and limits

- Copies are created with `create_new`, so a symlink planted at the backup name cannot redirect the write. A second copy in the same second gets a `-<n>` suffix.
- Tests live in `src/lib.rs` under `#[cfg(test)]`; the root `AGENTS.md` asks not to add a second harness.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: [[agent-host-config]].
- Third-party crates: `same-file`.

## Source and tests

- [`src/`](../../rust/file-backup/src): `lib.rs`.
- Crate README: [`rust/file-backup/README.md`](../../rust/file-backup/README.md).
- Changelog: [`rust/file-backup/CHANGELOG.md`](../../rust/file-backup/CHANGELOG.md).

Back to [[Modules]].

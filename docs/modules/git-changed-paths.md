---
title: git-changed-paths
tags:
  - rust-crates
  - module
---

# git-changed-paths

Lists the paths a git working tree changed relative to a base ref: commits since the merge base, staged and unstaged edits, untracked files that are not ignored, deleted files and both sides of a rename.

| | |
| --- | --- |
| Path | [`rust/git-changed-paths`](../../rust/git-changed-paths) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.85 |
| License | MIT |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `changed_paths(repo, base)`: returns `ChangedPaths`; paths are relative to the repository top level.
- `toplevel(repo)`: the repository top level.
- `Error`: includes `Directory` for a path that is missing or not a directory, `NotARepository` for a directory outside git, and `ShallowNoMergeBase` for a shallow clone with no common history.

## Behavior and limits

- It shells out to the `git` CLI (no shell, `-z` output), so `git` must be on `PATH`.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: [[scoped-check]].
- Third-party crates: `thiserror`.

## Source and tests

- [`src/`](../../rust/git-changed-paths/src): `lib.rs`.
- [`tests/`](../../rust/git-changed-paths/tests): integration tests.
- Crate README: [`rust/git-changed-paths/README.md`](../../rust/git-changed-paths/README.md).
- Changelog: [`rust/git-changed-paths/CHANGELOG.md`](../../rust/git-changed-paths/CHANGELOG.md).

Back to [[Modules]].

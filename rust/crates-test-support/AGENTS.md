# AGENTS.md

If an `AGENTS.md` or `CLAUDE.md` exists higher in the tree, follow it too. If it
conflicts with this file, ask the creator.

## What this crate is

Test fixtures shared by `git-changed-paths`, `cargo-changed-packages` and `scoped-check`. Dev-only
and never published.

## Rules

- Only what the tests of two or more crates use belongs here; a fixture of one crate stays there.
- No dependencies: published crates pull this in for their tests.
- Keep the host's git config out of every git call.

## Commands

```bash
cargo test -p git-changed-paths -p cargo-changed-packages -p scoped-check
cargo clippy -p crates-test-support --all-targets
cargo fmt
```

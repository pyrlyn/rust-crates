# AGENTS.md

If an `AGENTS.md` or `CLAUDE.md` exists higher in the tree, follow it too. If it
conflicts with this file, ask the creator.

## What this crate is

Compression for SQLite BLOB data behind one trait, `Compressor`. Every blob starts with a
one-byte algorithm tag; brotli, zstd and lz4 are optional features. The design is in `plan.md`.

## Rules

- `default = []` stays: without a feature no codec crate is linked. CI checks it.
- Tags are stored in users' databases. Never reuse one or change what follows it.
- Every way to decompress takes a limit, `DEFAULT_LIMIT` when the caller gives none. Nothing is
  allocated from a size a blob claims before it is checked.
- A change must build, test and lint in all 8 feature combinations (the loop is in `README.md`).

## Commands

```bash
cargo test -p sqlitex-compress --all-features
cargo clippy -p sqlitex-compress --all-features --all-targets -- -D warnings
cargo fmt
```

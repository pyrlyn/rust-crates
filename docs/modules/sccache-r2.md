---
title: sccache-r2
tags:
  - rust-crates
  - module
---

# sccache-r2

Library and binary that wire sccache to a Cloudflare R2 bucket from environment variables. When the credentials are missing it clears `RUSTC_WRAPPER`, so the build runs without a cache instead of failing.

| | |
| --- | --- |
| Path | [`rust/sccache-r2`](../../rust/sccache-r2) |
| Kind | library and binary (`sccache-r2`) |
| Version | 0.1.0-alpha.1 |
| Edition | 2024 |
| Minimum Rust | 1.91 |
| License | MIT |
| Publishing | releasable (no `publish = false`) |

## Entry points

- Binary commands: `env` (print `NAME=value` lines), `shell` (print `export` lines), `github` (append to `$GITHUB_ENV`, mask the credentials, write `enabled` to `$GITHUB_OUTPUT`), `check` (restart the sccache server against the bucket and print stats), `stats`. Flag `--read-only`.
- Input variables: `R2_ACCESS_KEY_ID` or `AWS_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` or `AWS_SECRET_ACCESS_KEY`, `SCCACHE_BUCKET`, `SCCACHE_ENDPOINT`, `SCCACHE_R2_READ_ONLY`.
- Library: `Config::from_env(read_only)` and `Config::from_lookup(..)` return an `Outcome`; `Outcome::env()` gives the pairs to export, `Outcome::is_secret(name)` says which must not be printed, `Outcome::enabled()` whether the cache is on.
- `validate_endpoint`, `validate_bucket`, `render`, `render_shell`.

## Behavior and limits

- A configured but wrong backend (an endpoint that is not an R2 URL, an invalid bucket name) is an `Error`, not "off".
- `check` and `stats` need `sccache` on `PATH`.
- The crate has no dependencies.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: none.

## Source and tests

- [`src/`](../../rust/sccache-r2/src): `lib.rs`, `main.rs`.
- [`tests/`](../../rust/sccache-r2/tests): integration tests.
- Crate README: [`rust/sccache-r2/README.md`](../../rust/sccache-r2/README.md).
- Changelog: [`rust/sccache-r2/CHANGELOG.md`](../../rust/sccache-r2/CHANGELOG.md).

Back to [[Modules]].

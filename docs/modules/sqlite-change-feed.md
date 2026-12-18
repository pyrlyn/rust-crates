---
title: sqlite-change-feed
tags:
  - rust-crates
  - module
---

# sqlite-change-feed

Change feed for a SQLite database shared between processes. It polls `PRAGMA data_version` through Diesel, which moves when another connection commits and stays put for the caller's own commits.

| | |
| --- | --- |
| Path | [`rust/sqlite-change-feed`](../../rust/sqlite-change-feed) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | MIT OR Apache-2.0 |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `ChangeToken::new(&mut conn)`: take a token for a connection.
- `ChangeToken::poll(&mut conn)`: `true` when another connection committed since the last poll.
- `data_version(&mut conn)`: the raw pragma value.

## Behavior and limits

- Pull-based: no thread and no timer. It does not say which table changed.
- The crate enables only Diesel's `sqlite` feature, so the application chooses bundled SQLite, the system library or SQLCipher.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `diesel`, `thiserror`.

## Source and tests

- [`src/`](../../rust/sqlite-change-feed/src): `lib.rs`.
- [`tests/`](../../rust/sqlite-change-feed/tests): integration tests.
- Crate README: [`rust/sqlite-change-feed/README.md`](../../rust/sqlite-change-feed/README.md).
- Changelog: [`rust/sqlite-change-feed/CHANGELOG.md`](../../rust/sqlite-change-feed/CHANGELOG.md).

Back to [[Modules]].

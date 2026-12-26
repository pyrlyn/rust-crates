---
title: llm-testkit
tags:
  - rust-crates
  - module
---

# llm-testkit

Re-exports `llm_http::cassette`, so a host with its own HTTP stack can record and replay HTTP bodies in its tests without naming the `test-util` feature of [[llm-http]].

| | |
| --- | --- |
| Path | [`rust/llm-testkit`](../../rust/llm-testkit) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `cassette`: the module of [[llm-http]], unchanged. `Cassette` records a request, a status and a response, saves them with secrets masked, and replays by the masked request.

## Behavior and limits

- It opens no socket and has no masker of its own.
- `llm-http` is taken without default features, so `reqwest` and `keyring` are not pulled in.

## Dependencies

- Workspace crates it depends on: [[llm-http]].
- Workspace crates that depend on it: none.
- Third-party crates: none.

## Source and tests

- [`src/`](../../rust/llm-testkit/src): `lib.rs`.
- [`tests/`](../../rust/llm-testkit/tests): integration tests.
- Crate README: [`rust/llm-testkit/README.md`](../../rust/llm-testkit/README.md).
- Changelog: [`rust/llm-testkit/CHANGELOG.md`](../../rust/llm-testkit/CHANGELOG.md).

Back to [[Modules]].

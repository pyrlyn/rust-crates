---
title: llm-http
tags:
  - rust-crates
  - module
---

# llm-http

HTTP plumbing for LLM provider wires: credential lookup, auth headers, error mapping, retry with backoff and Server-Sent-Events framing. Error and event types come from [[llm-wire]].

| | |
| --- | --- |
| Path | [`rust/llm-http`](../../rust/llm-http) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `http`: `client_with_timeout` (feature `reqwest`), `resolve_key` (feature `keyring`: env var first, then the platform keyring), `resolve_key_with`, `keyring_enabled`, `bearer`, `api_key`, `error_message`, `parse_context_too_long`, `map_http_error`.
- `retry`: `Policy`, `retryable`, `stream_with_retry`, `stream_with_retry_with` (the backoff sleep passed in).
- `sse` (feature `sse`): `sse_stream`, `parse_sse_str`, `SseFrame`.
- `Transport`: base URL, key env var, idle timeout and max retries; the section every wire's constructor takes.
- `cassette` (feature `test-util`): `Cassette`, record and replay HTTP bodies with secrets masked.

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `keyring` | yes | `dep:keyring` |
| `reqwest` | yes | `dep:reqwest` |
| `sse` | yes | `dep:bytes`, `dep:eventsource-stream`, `dep:futures` |
| `test-util` | no | `llm-wire/test-util`, `dep:serde` |

## Behavior and limits

- A retry happens only before the first event reached the caller.
- With `default-features = false` the crate builds without `keyring`, `reqwest` and `eventsource-stream`, and compiles for `wasm32-unknown-unknown`; CI tests that build and checks with `cargo tree` that it links none of the three.

## Dependencies

- Workspace crates it depends on: [[llm-wire]].
- Workspace crates that depend on it: [[llm-wire-anthropic]], [[llm-wire-openai]], [[llm-testkit]].
- Third-party crates: `bytes`, `eventsource-stream`, `futures`, `http`, `keyring`, `reqwest`, `serde`, `serde_json`, `tokio`, `tokio-util`, `web-time`.

## Source and tests

- [`src/`](../../rust/llm-http/src): `cassette.rs`, `http.rs`, `lib.rs`, `retry.rs`, `sse.rs`, `transport.rs`.
- Crate README: [`rust/llm-http/README.md`](../../rust/llm-http/README.md).
- Changelog: [`rust/llm-http/CHANGELOG.md`](../../rust/llm-http/CHANGELOG.md).

Back to [[Modules]].

---
title: llm-wire
tags:
  - rust-crates
  - module
---

# llm-wire

The provider contract an agent loop depends on instead of any model backend: the `Provider` trait, the neutral request it takes and the event stream it returns. Shapes and serde/schemars derives only; no wire format and no I/O.

| | |
| --- | --- |
| Path | [`rust/llm-wire`](../../rust/llm-wire) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Provider` (`traits`): `stream` takes a `Request` and forwards `ProviderEvent`s on a channel; `capabilities` tells the loop what the backend supports.
- `types`: `Request`, `Message`, `Content`, `ToolSpec`, `ProviderEvent`, `Usage`, `StopReason`, `Risk`, `Concurrency`, `Tier`, `Job`, `Effort`, `ModelId`, `ProviderId`.
- `errors`: `ProviderError`.
- `model`: `ProviderModel`, `Capabilities`.
- `effort`: `effort_for`, `Api`, `WireEffort`, `supports_adaptive_thinking`.
- `ids`: `CallId`, `ArchiveId`, declared with the `ulid_id!` macro.
- `test_util` (feature `test-util`): `scripted` (a TOML scenario format) and `replay` (cassette hashing, secret redaction and writing).

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `test-util` | no | `dep:figment`, `dep:sha2` |

## Behavior and limits

- CI builds it for `wasm32-unknown-unknown`.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: [[agent-loop]], [[llm-catalog]], [[llm-http]], [[llm-wire-anthropic]], [[llm-wire-openai]].
- Third-party crates: `async-trait`, `figment`, `getrandom`, `schemars`, `serde`, `serde_json`, `sha2`, `thiserror`, `tokio`, `tokio-util`, `ulid`.

## Source and tests

- [`src/`](../../rust/llm-wire/src): `effort.rs`, `errors.rs`, `ids.rs`, `lib.rs`, `model.rs`, `test_util`, `traits.rs`, `types.rs`.
- Crate README: [`rust/llm-wire/README.md`](../../rust/llm-wire/README.md).
- Changelog: [`rust/llm-wire/CHANGELOG.md`](../../rust/llm-wire/CHANGELOG.md).

Back to [[Modules]].

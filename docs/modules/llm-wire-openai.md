---
title: llm-wire-openai
tags:
  - rust-crates
  - module
---

# llm-wire-openai

The OpenAI wires over [[llm-wire]] and [[llm-http]]: Chat Completions, also used for OpenAI-compatible endpoints, and the Responses API.

| | |
| --- | --- |
| Path | [`rust/llm-wire-openai`](../../rust/llm-wire-openai) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `chat`: `build_body(req, caps)`, `OpenAiChatStream` (`feed`, `finish`, `usage`), `OpenAiChatProvider`.
- `responses`: `build_body(req)`, `OpenAiResponsesStream`, `OpenAiResponsesProvider`; request and event types come from `async-openai`'s `response-types`.

## Behavior and limits

- Each wire is a pure request translator, a pure SSE-to-`ProviderEvent` state machine and a thin client that implements `llm_wire::Provider` with retry before the first event.
- The crate doc explains why the two wires are not generalized behind one translator: the formats disagree about where system text, reasoning and tool results live.

## Dependencies

- Workspace crates it depends on: [[llm-http]], [[llm-wire]].
- Workspace crates that depend on it: none.
- Third-party crates: `async-openai`, `async-trait`, `futures`, `reqwest`, `serde`, `serde_json`, `tokio`, `tokio-util`.

## Source and tests

- [`src/`](../../rust/llm-wire-openai/src): `chat.rs`, `lib.rs`, `responses.rs`, `snapshots`, `wire.rs`.
- Crate README: [`rust/llm-wire-openai/README.md`](../../rust/llm-wire-openai/README.md).
- Changelog: [`rust/llm-wire-openai/CHANGELOG.md`](../../rust/llm-wire-openai/CHANGELOG.md).

Back to [[Modules]].

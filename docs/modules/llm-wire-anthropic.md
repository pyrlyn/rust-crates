---
title: llm-wire-anthropic
tags:
  - rust-crates
  - module
---

# llm-wire-anthropic

The Anthropic Messages wire over [[llm-wire]] and [[llm-http]]: request translation, the SSE stream parser and a streaming client.

| | |
| --- | --- |
| Path | [`rust/llm-wire-anthropic`](../../rust/llm-wire-anthropic) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `AnthropicProvider`: implements `llm_wire::Provider`; `new`, `with_key`, `headers`, `betas`, `build_cfg`.
- `request::build_body(req, cfg)`: a `llm_wire::Request` to the JSON body for `POST /v1/messages`, with `cache_control` breakpoints (`MAX_BREAKPOINTS` is 4), `output_config.effort` and adaptive `thinking`. Pure function.
- `stream::AnthropicStream`: `feed` SSE frames, get `ProviderEvent`s; `usage()`.
- `CacheTtl`, `ANTHROPIC_VERSION`, `FALLBACKS_BETA`, `resolve_workspace_id`.

## Behavior and limits

- The wire types are generated at build time by `build.rs` with typify from the vendored OpenAPI spec in `schema/`; they stay private to the crate.
- Request rules are covered by snapshot tests (`src/snapshots`, `fixtures/`).

## Dependencies

- Workspace crates it depends on: [[llm-http]], [[llm-wire]].
- Workspace crates that depend on it: none.
- Third-party crates: `async-trait`, `futures`, `reqwest`, `serde`, `serde_json`, `tokio`, `tokio-util`.

## Source and tests

- [`src/`](../../rust/llm-wire-anthropic/src): `lib.rs`, `request.rs`, `snapshots`, `stream.rs`, `wire.rs`.
- Crate README: [`rust/llm-wire-anthropic/README.md`](../../rust/llm-wire-anthropic/README.md).
- Changelog: [`rust/llm-wire-anthropic/CHANGELOG.md`](../../rust/llm-wire-anthropic/CHANGELOG.md).

Back to [[Modules]].

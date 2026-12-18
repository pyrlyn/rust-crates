---
title: mcp-client-host
tags:
  - rust-crates
  - module
---

# mcp-client-host

The client half of an MCP host over `rmcp`: discovery of declared servers, a fail-open `connect_all`, OAuth with an injectable token store, elicitation mapping and deferred, namespaced tools.

| | |
| --- | --- |
| Path | [`rust/mcp-client-host`](../../rust/mcp-client-host) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `discovery`: `discover`, `discover_with`, `add_plugin`, `expand`, `project_file`; merges the host's config, the project's `.mcp.json` and `~/.claude.json`.
- `client`: `connect_all`, `McpClient` (`connect`, `from_transport`, `tools`, `close`), `Host`, `McpHandler`, `ClientError`.
- `auth`: the `Secrets` trait, `Memory`, `manager`, `login`, `logout`, `status`; the authorization-code flow with PKCE through a loopback redirect.
- `elicit`: `fields`, `prompt`, `Field`, `Kind`, `Format`.
- `tool`: `McpTool`, named `mcp__<server>__<tool>`.
- `config`: `ServerConfig`. `keyring` (feature `keyring`): a keyring-backed store.

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `keyring` | no | `dep:keyring` |

## Behavior and limits

- A server that cannot start becomes a notice, not an error, and does not stop the others.
- Servers connect over stdio or Streamable HTTP.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `async-trait`, `keyring`, `reqwest`, `rmcp`, `serde_json`, `thiserror`, `tokio`, `tokio-util`.

## Source and tests

- [`src/`](../../rust/mcp-client-host/src): `asking.rs`, `auth.rs`, `client.rs`, `config.rs`, `discovery.rs`, `elicit.rs`, `keyring.rs`, `lib.rs`, `tool.rs`.
- [`tests/`](../../rust/mcp-client-host/tests): integration tests.
- Crate README: [`rust/mcp-client-host/README.md`](../../rust/mcp-client-host/README.md).
- Changelog: [`rust/mcp-client-host/CHANGELOG.md`](../../rust/mcp-client-host/CHANGELOG.md).

Back to [[Modules]].

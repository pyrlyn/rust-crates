---
title: agent-host-config
tags:
  - rust-crates
  - module
---

# agent-host-config

Registers and unregisters an MCP server in an agent host's JSON config file, changing only the caller's entry.

| | |
| --- | --- |
| Path | [`rust/agent-host-config`](../../rust/agent-host-config) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98.1 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `register_mcp(apply, path, name, command, args)` and `unregister_mcp(apply, path, name)`.
- `register_server`, `unregister_server`: the same for a dotted key and any entry value.
- `entry_at(path, key, name)`: read an entry, for an ownership check before removal.
- `Apply { dry_run, backup }`, `NO_CHANGES`, `mcp_entry`, `write`, `write_atomic`.

## Behavior and limits

- The file is edited through a lossless syntax tree (`jsonc-parser`), so other keys, comments and indentation survive.
- The write is atomic, a second apply returns `NO_CHANGES`, and `Apply::backup` copies the old file first through [[file-backup]].
- Hosts that keep MCP servers in TOML are not covered; the crate README points to its `ideas.md`.

## Dependencies

- Workspace crates it depends on: [[file-backup]].
- Workspace crates that depend on it: none.
- Third-party crates: `anyhow`, `jsonc-parser`, `serde_json`.

## Source and tests

- [`src/`](../../rust/agent-host-config/src): `lib.rs`.
- Crate README: [`rust/agent-host-config/README.md`](../../rust/agent-host-config/README.md).
- Changelog: [`rust/agent-host-config/CHANGELOG.md`](../../rust/agent-host-config/CHANGELOG.md).

Back to [[Modules]].

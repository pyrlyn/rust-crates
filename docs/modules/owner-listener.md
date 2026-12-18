---
title: owner-listener
tags:
  - rust-crates
  - module
---

# owner-listener

Owner-only local RPC transport for a per-user agent: a Unix socket or a Windows named pipe that only the owning user can reach, with peer information exposed through tonic's `Connected` trait, plus login-service install.

| | |
| --- | --- |
| Path | [`rust/owner-listener`](../../rust/owner-listener) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.99 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | `publish = false`: not released to crates.io |

## Entry points

- `unix::bind(path)`: bind a socket in a `0700` directory with mode `0600`; connections carry `UnixConnectInfo` (peer uid and pid, `is_owner`).
- `pipe::bind(name)` and `pipe::connect(name)`: a named pipe with a DACL for the current user's SID; `PipeConnectInfo` carries the client pid and `PipeClient::server_pid()` the server pid.
- `service`: install the process as a LaunchAgent, a systemd user unit or a Task Scheduler logon task, through a `ServiceManager` trait that tests replace with a fake.
- `validate_pipe_name`, `user_only_dacl`, `Error`.

## Behavior and limits

- Same-user malware is out of scope: any process of the owning user can connect.
- The crate README says to depend on it with a git pin, since it is not published.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `rustix`, `thiserror`, `tokio`, `tokio-stream`, `tokio-util`, `tonic`, `tracing`, `windows-sys`.

## Source and tests

- [`src/`](../../rust/owner-listener/src): `error.rs`, `lib.rs`, `pipe.rs`, `pipe_name.rs`, `sddl.rs`, `security.rs`, `service`, `unix.rs`.
- Crate README: [`rust/owner-listener/README.md`](../../rust/owner-listener/README.md).

Back to [[Modules]].

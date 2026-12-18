---
title: proc-sandbox
tags:
  - rust-crates
  - module
---

# proc-sandbox

Confines a child process and the paths handed to it: Seatbelt on macOS, bubblewrap or Landlock plus seccomp on Linux, and a path guard for workspace roots.

| | |
| --- | --- |
| Path | [`rust/proc-sandbox`](../../rust/proc-sandbox) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `sandbox::command(policy, roots, writable_roots, shell, command)`: a `std::process::Command` for `<shell> -c <command>` under the policy.
- `sandbox::argv(policy, roots, writable_roots, program)`: the wrapped argv for a program that only has an argv.
- `sandbox::backend(linux)`: what confines commands on this host.
- `path::confine(roots, cwd, input)`: resolve a path string from an untrusted caller and refuse anything that escapes the roots.
- `SandboxPolicy`, `SandboxMode`, `LinuxBackend`, `ConfineError`.

## Behavior and limits

- On other hosts the command runs bare and the caller decides whether that is acceptable. `SandboxMode::DangerFullAccess` always runs bare.
- The Landlock backend cannot wrap an argv; `argv` refuses it with `ErrorKind::Unsupported`.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `landlock`, `nix`, `seccompiler`, `thiserror`.

## Source and tests

- [`src/`](../../rust/proc-sandbox/src): `lib.rs`, `path.rs`, `policy.rs`, `sandbox`.
- Crate README: [`rust/proc-sandbox/README.md`](../../rust/proc-sandbox/README.md).
- Changelog: [`rust/proc-sandbox/CHANGELOG.md`](../../rust/proc-sandbox/CHANGELOG.md).

Back to [[Modules]].

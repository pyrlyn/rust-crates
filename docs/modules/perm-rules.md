---
title: perm-rules
tags:
  - rust-crates
  - module
---

# perm-rules

Decides whether a tool call runs, asks or is refused, from rules a user wrote. The engine is pure: rules compile once from strings and a decision needs no I/O.

| | |
| --- | --- |
| Path | [`rust/perm-rules`](../../rust/perm-rules) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Engine::compile(rules, grammar, .., cwd)` and `Engine::decide(call, mode, policy, sandbox, grants)`, which returns an `Outcome`.
- `RuleSet` (`allow`, `deny`, `ask` lists), `Rule`, `Subject`, `Grammar`.
- `Call`, `Risk`, `PermissionMode`, `ApprovalPolicy`, `SandboxMode`, `DecidedBy`, `Why`, `Segments`.
- `policy`: `next_mode`, `narrower`, `exec_path`, `ExecPath`.
- `grants_for(call)`, `why_text(why)`.

## Behavior and limits

- Rules use Claude Code's string form, for example `Bash(git commit:*)`, `Edit(src/**)`, `WebFetch(domain:x.com)`, `mcp__srv__*` or a bare tool name.
- Order, first hit wins: deny rule, `Bypass`, `Plan`, allow rule, ask rule, session grant, `Untrusted` policy, then what the call's `Risk` needs.
- For a split shell line one deny or ask hit is enough, and allow needs every command.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `globset`, `thiserror`.

## Source and tests

- [`src/`](../../rust/perm-rules/src): `lib.rs`, `policy.rs`, `rules.rs`, `types.rs`.
- [`tests/`](../../rust/perm-rules/tests): integration tests.
- Crate README: [`rust/perm-rules/README.md`](../../rust/perm-rules/README.md).
- Changelog: [`rust/perm-rules/CHANGELOG.md`](../../rust/perm-rules/CHANGELOG.md).

Back to [[Modules]].

---
title: agent-ext
tags:
  - rust-crates
  - module
---

# agent-ext

Extension points an agent host loads from files a user or a repository wrote: `SKILL.md` skills and Claude-Code-style shell hooks. Both are treated as untrusted input and fail open: a broken skill or hook is reported and skipped.

| | |
| --- | --- |
| Path | [`rust/agent-ext`](../../rust/agent-ext) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `skills`: `skill_dirs`, `discover(dirs)` (scans `<dir>/*/SKILL.md`), `index(skills)` (one line per skill for the prompt), `SkillTool` (the deferred `skill` tool: `spec`, `subject`, `call`).
- `hooks`: `ShellHooks` (runs the `[[hooks.<Event>]]` commands of a `HooksConfig`), `HookChain`, `chain`, `with_context`, and the types `Hook`, `HookConfig`, `HookEvent`, `HookOutcome`.
- `frontmatter`: `split`, `parse`, `names`.

## Behavior and limits

- Hook protocol: JSON payload on stdin; exit code 2 blocks; JSON on stdout can block, rewrite the input or add context. A hook runs under a timeout that kills its process group.
- In a chain the first `Block` or `Failed` ends it and a `Modify` feeds the steps after it.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `async-trait`, `nix`, `regex`, `schemars`, `serde`, `serde-saphyr`, `serde_json`, `thiserror`, `tokio`.

## Source and tests

- [`src/`](../../rust/agent-ext/src): `frontmatter.rs`, `hooks`, `hooks.rs`, `lib.rs`, `skills.rs`.
- [`tests/`](../../rust/agent-ext/tests): integration tests.
- Crate README: [`rust/agent-ext/README.md`](../../rust/agent-ext/README.md).
- Changelog: [`rust/agent-ext/CHANGELOG.md`](../../rust/agent-ext/CHANGELOG.md).

Back to [[Modules]].

---
title: agent-loop
tags:
  - rust-crates
  - module
---

# agent-loop

A neutral LLM agent turn loop: submissions go in, events come out. One turn is a sequence of provider calls, each followed by its tool batch, until the model answers without tools, the step limit is hit or the turn is interrupted. The model is any `llm_wire::Provider` (see [[llm-wire]]).

| | |
| --- | --- |
| Path | [`rust/agent-loop`](../../rust/agent-loop) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Agent::new(parts, config)`, `Agent::with_history(..)`, `submit(Submission)`, `interrupt()`, `history()`, `state()`.
- `Submission`, `Event` and the tool-call, approval and error shapes (`types`).
- The seams (`traits`): `Tools` (executor), `Approvals` (gate: allow, deny or ask), `Context` (builds each request from the history), `EventSink`.
- `Config`: includes `parallel_tools` and `tool_output_cap`.
- `ids`: `TurnId`, `ItemId`.

## Behavior and limits

- Every tool call passes the `Approvals` gate first; no tool runs before an allow.
- `interrupt` cancels the provider stream, the running tools and any approval wait.

## Dependencies

- Workspace crates it depends on: [[llm-wire]].
- Workspace crates that depend on it: none.
- Third-party crates: `async-trait`, `serde`, `serde_json`, `thiserror`, `tokio`, `tokio-util`.

## Source and tests

- [`src/`](../../rust/agent-loop/src): `agent.rs`, `dispatch.rs`, `ids.rs`, `lib.rs`, `stream.rs`, `testkit.rs`, `traits.rs`, `types.rs`.
- Crate README: [`rust/agent-loop/README.md`](../../rust/agent-loop/README.md).
- Changelog: [`rust/agent-loop/CHANGELOG.md`](../../rust/agent-loop/CHANGELOG.md).

Back to [[Modules]].

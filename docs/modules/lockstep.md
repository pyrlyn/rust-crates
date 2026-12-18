---
title: lockstep
tags:
  - rust-crates
  - module
---

# lockstep

Locks that cannot deadlock, by one global acquisition order or lock-free structures. The crate is a skeleton: its modules hold only their intended design and nothing is implemented yet.

| | |
| --- | --- |
| Path | [`rust/lockstep`](../../rust/lockstep) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2021 |
| Minimum Rust | 1.86 |
| License | GPL-3.0-or-later (workspace default) |
| Publishing | `publish = false`: not released to crates.io |

## Entry points

- Modules declared in `src/lib.rs`: `detect`, `guard`, `lockfree`, `ordered`.
- The intended API (`OrderedMutex`, `OrderedRwLock`, a runtime order detector) is described as planned in the crate README and its `plan.md`.

## Behavior and limits

- The research behind the design is [[rust/lockstep/docs/research|lockstep research]].
- The crate has its own `AGENTS.md` and plan files.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: none.

## Source and tests

- [`src/`](../../rust/lockstep/src): `detect.rs`, `guard.rs`, `lib.rs`, `lockfree`, `ordered`, `testing`.
- Crate README: [`rust/lockstep/README.md`](../../rust/lockstep/README.md).

Back to [[Modules]].

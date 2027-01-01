---
title: lockstep
tags:
  - rust-crates
  - module
---

# lockstep

Locks that cannot deadlock, by one global acquisition order or lock-free structures. The ordered locks and the lock-free types work; the run-time detector holds only its intended design.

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

- `levels!` declares the lock levels from one ordered list.
- `ordered`: `RootToken`, `OrderedMutex`, `OrderedRwLock` and `MutexGroup` (several mutexes of one level at once).
- `guard`: the guards these locks return.
- `lockfree`: `Queue` and `Stack`, which need no level and no token. `pop` returns a `Popped`, which lends the value.
- `detect` is described as planned in the crate README and its `plan.md`.

## Behavior and limits

- Taking a lock out of order does not compile. A second root token in one thread is refused at run time.
- No `Condvar` and no `async`: see the limitations in the crate README.
- The research behind the design is [[rust/lockstep/docs/research|lockstep research]].
- The crate has its own `AGENTS.md` and plan files.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `sdd`.

## Source and tests

- [`src/`](../../rust/lockstep/src): `detect.rs`, `guard.rs`, `lib.rs`, `lockfree`, `ordered`, `testing`.
- [`tests/ordered.rs`](../../rust/lockstep/tests/ordered.rs) and [`tests/lockfree.rs`](../../rust/lockstep/tests/lockfree.rs); the `compile_fail` examples are in the docs of `src/ordered`.
- Crate README: [`rust/lockstep/README.md`](../../rust/lockstep/README.md).

Back to [[Modules]].

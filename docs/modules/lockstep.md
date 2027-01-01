---
title: lockstep
tags:
  - rust-crates
  - module
---

# lockstep

Locks that cannot deadlock, by one global acquisition order or lock-free structures. The ordered locks, the run-time detector for ranks and the lock-free types work.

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
- `ordered`: `RootToken`, `OrderedMutex`, `OrderedRwLock`, `MutexGroup` (several mutexes of one level at once) and `RankedMutex` (one level, order known only at run time).
- `guard`: the guards these locks return.
- `lockfree`: `Queue` and `Stack`, which need no level and no token. `pop` returns a `Popped`, which lends the value.
- `detect` checks the ranks of `RankedMutex`: with debug assertions, or with the `detector` feature in release builds. `on_violation` switches between a panic and a line on standard error.

## Behavior and limits

- Taking a lock out of order does not compile. A second root token in one thread is refused at run time.
- Locks of `std` and `parking_lot` are outside the order. The clippy config in [`clippy/`](../../rust/lockstep/clippy) rejects them in code that enables it.
- A release build without the `detector` feature does not check ranks.
- No `Condvar` and no `async`: see the limitations in the crate README.
- The research behind the design is [[rust/lockstep/docs/research|lockstep research]].
- The crate has its own `AGENTS.md` and plan files.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `sdd`; `parking_lot` in tests only, `loom` with `--cfg loom` only.

## Source and tests

- [`src/`](../../rust/lockstep/src): `detect.rs`, `guard.rs`, `lib.rs`, `lockfree`, `ordered`, `sync.rs`, `testing`.
- [`tests/ordered.rs`](../../rust/lockstep/tests/ordered.rs), [`tests/detect.rs`](../../rust/lockstep/tests/detect.rs), [`tests/lockfree.rs`](../../rust/lockstep/tests/lockfree.rs) and [`tests/outside_locks.rs`](../../rust/lockstep/tests/outside_locks.rs), which runs clippy. [`tests/loom.rs`](../../rust/lockstep/tests/loom.rs) has model tests, which need `--cfg loom`, and [`tests/stress.rs`](../../rust/lockstep/tests/stress.rs) runs many threads; the `compile_fail` examples are in the docs of `src/ordered`.
- Crate README: [`rust/lockstep/README.md`](../../rust/lockstep/README.md).

Back to [[Modules]].

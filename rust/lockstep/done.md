# lockstep — completed tasks

### T1. Research and choose the approach

`docs/research.md` compares the Rust crates (`lock_tree`, `lock_ordering`, `ordered-locks`,
happylock, `tracing-mutex`, `no_deadlocks`, `parking_lot`'s deadlock detection), Go channels,
Erlang message passing and Haskell STM, the lock-free crates and loom/shuttle, with registry
versions and primary sources checked on 2026-10-25. Decision: a global lock order checked at
compile time through marker-type levels generated from one ordered list and a mutably borrowed
token (root from a thread-local check), same-level locks taken together in address order, over
`std::sync` locks; a run-time rank detector only for run-time ranks; `scc` for the lock-free
queue and stack; loom for model tests; async out of scope. A probe on rustc 1.99.1 showed const
generic levels fail only at `cargo build`, not `cargo check`, which ruled them out. Cards T2–T9
and the module docs were updated to match. Checked with `cargo test -p lockstep`, clippy with
`-D warnings` and `cargo fmt --check`.

### T2. Lock levels and an acquisition API with a global order

`levels!` turns one ordered list into marker types and implements `After` for every pair.
`RootToken::take` gives one root token per thread and `None` while it lives; locking takes
`&mut` of a token and returns a `Token` of the lock's level, only when that level is after the
token's. Neither token is `Send`. Locking out of order is an error of `cargo check`, shown by
`compile_fail` examples in the docs of `ordered`.

### T3. Mutex and RwLock wrappers with order checking

`OrderedMutex` and `OrderedRwLock` over the `std` locks, and `MutexGroup`, which takes several
mutexes of one level in address order and refuses a lock listed twice. Poisoning behaves as in
`std`. The guards are our own types, because `Condvar` takes a lock again when it wakes, and a
`std` guard would let it do so out of order. Tests in `tests/ordered.rs` cover nesting, guard
drop order, poisoning and the group.

### T4. Lock-free queue and stack

`lockfree::Queue` and `lockfree::Stack` wrap the types of `sdd`, so `unsafe_code = "forbid"`
stays. The card named `scc`, whose version 3.4.1 moved these types to `sdd` (decision 8). `pop`
returns a `Popped`, which lends the value. Tests in `tests/lockfree.rs` run four producers and
four consumers at once and check that each value comes out once and that the queue keeps the order
of each producer.

### T5. Detect locks taken outside the crate

`clippy/clippy.toml` is a `disallowed-types` list with the `Mutex` and `RwLock` types of `std` and
`parking_lot`; the README says how to enable it. `tests/outside_locks.rs` runs clippy with that file
on `tests/fixtures/outside_locks.rs`, which takes each listed lock, and checks that every one is
reported.

### T6. Runtime order-violation detector

`RankedMutex` is a mutex of a level with a rank. Levels stay checked at compile time, by the new
trait `AtOrAfter`, and `detect` compares the ranks within a level: it keeps the ranks each thread
holds and reports a lock that is not above all of them, before the thread waits. On with debug
assertions or the `detector` feature; `on_violation` chooses between a panic and a line on standard
error. Tests in `tests/detect.rs` pass in a debug build and in release builds with and without the
feature; the log mode runs in a process of its own.

### T7. Model and stress tests

`src/sync.rs` chooses the locks the crate is built on: those of `std`, or those of loom with
`--cfg loom`. The models in `tests/loom.rs` nest levels, readers and writers, a group listed both
ways round and ranks, and check the root token; one more shows that loom finds the deadlock of two
plain mutexes. `tests/stress.rs` runs 16 threads that hold up to six locks each, and fails on a
deadlock instead of hanging. CI runs the stress test on every platform and the models on Linux. The
lock-free types are not modelled, because `sdd` does not use the types of loom.

# lockstep

Locks that cannot deadlock: one global acquisition order, or lock-free
structures. The ordered locks, the detector for ranks known only at run time
and the lock-free queue and stack work. What is left is in `plan.md`.

## How it works

Every lock has a level. A thread may only take a lock above every level it
already holds, so no cycle of waiting threads can form. The levels are marker
types from one ordered list, and taking a lock needs a token that says which
level the thread holds, so the wrong order does not compile.

```rust
use lockstep::ordered::{MutexGroup, OrderedMutex, OrderedRwLock, RootToken};

lockstep::levels!(Config, Account);

let config: OrderedRwLock<Config, i64> = OrderedRwLock::new(1);
let from: OrderedMutex<Account, i64> = OrderedMutex::new(100);
let to: OrderedMutex<Account, i64> = OrderedMutex::new(0);

// One per thread: take it near the top and pass it down.
let mut root = RootToken::take().expect("no other root token in this thread");

let (fee, mut token) = config.read(&mut root).unwrap();
// Locks of one level are taken together.
let group = MutexGroup::new([&from, &to]).unwrap();
let (mut accounts, _token) = group.lock(&mut token).unwrap();
*accounts[0] -= 30 + *fee;
*accounts[1] += 30;
```

The guarantee holds only if all locking goes through this crate. One lock
taken outside it can break the order.

### An order known only at run time

Some locks share a level, and their order depends on data: one lock per
record, for example, ordered by id. `RankedMutex` takes that id as its rank. A
thread may take a second lock of the level if its rank is higher:

```rust
use lockstep::ordered::{RankedMutex, RootToken};

lockstep::levels!(Record);

let parent: RankedMutex<Record, i64> = RankedMutex::new(7, 100);
let child: RankedMutex<Record, i64> = RankedMutex::new(12, 0);

let mut root = RootToken::take().expect("no other root token in this thread");
let (mut parent, mut token) = parent.lock(&mut root).unwrap();
let (mut child, _token) = child.lock(&mut token).unwrap();
*parent -= 30;
*child += 30;
```

The compiler cannot check ranks, so the detector does while the program runs.
It reports the wrong order before the thread waits, with both locks, the lines
that took them and the thread, even if no other thread is in the way.

### Without a lock

Values that only move between threads need no lock. `Queue` and `Stack` never
wait for another thread, so they have no level and need no token:

```rust
use lockstep::lockfree::Queue;

let jobs = Queue::new();
std::thread::scope(|scope| {
    scope.spawn(|| jobs.push("index"));
});
assert_eq!(*jobs.pop().unwrap(), "index");
```

A popped value is lent, not given away, and is dropped some time later. Clone
it to keep it.

## Enable

Add `lockstep` as a dependency, list the levels once with `levels!`, and
replace `Mutex`/`RwLock` with `OrderedMutex`/`OrderedRwLock`.

To find locks taken outside the crate, copy [`clippy/clippy.toml`](clippy/clippy.toml)
to the root of your workspace. If you have a `clippy.toml`, add the
`disallowed-types` list to it, because clippy reads one file only. Clippy then
warns about the `Mutex` and `RwLock` types of `std` and `parking_lot`. Make that
an error in `Cargo.toml`:

```toml
[lints.clippy]
disallowed_types = "deny"
```

Allow the lint where such a lock is right, for example around one that never
meets another lock.

The detector is on in builds with debug assertions. To have it in release
builds too, enable the `detector` feature.

## Disable

Compile-time checks cannot be disabled. The detector is off in a release build
without the `detector` feature. Where it is on, it panics, or writes a line to
standard error and goes on:

```rust
use lockstep::detect::{on_violation, OnViolation};

on_violation(OnViolation::Log);
```

## Test

```sh
cargo test -p lockstep
cargo test -p lockstep --release                       # the detector is off
cargo test -p lockstep --release --features detector   # the detector is on
RUSTFLAGS="--cfg loom" cargo test -p lockstep --test loom --target-dir target/loom
```

The last command runs the model tests. [loom](https://docs.rs/loom) runs each of
them in every order in which two threads can interleave, and fails when they
wait for each other. They cover the ordered locks, the detector and the root
token, not the lock-free types, whose code is in `sdd`. `tests/stress.rs` runs 16
threads on the real locks.

Do not build your own program with `--cfg loom` unless it is a loom model: the
locks of lockstep then work inside a model only.

## Limitations

- Locks outside the crate are not covered. The clippy config finds them in your
  code, not in the crates you depend on.
- Ranks are not checked in a release build without the `detector` feature, so a
  wrong order among locks of one level can deadlock there.
- Use one `levels!` list per program: locks of two lists cannot be nested.
- No `Condvar`: it takes a lock again when it wakes, which the order cannot check.
- A token belongs to a thread, so the locks do not fit `async` tasks.
- The lock-free types drop their values late, maybe on another thread or never.
- Not published (`publish = false`).

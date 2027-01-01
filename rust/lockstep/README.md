# lockstep

Locks that cannot deadlock: one global acquisition order, or lock-free
structures. The ordered locks and the lock-free queue and stack work; the
run-time detector is planned, see `plan.md`.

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
replace `Mutex`/`RwLock` with `OrderedMutex`/`OrderedRwLock`. A clippy
`disallowed-types` config that rejects other locks is planned.

## Disable

Compile-time checks cannot be disabled. Planned: the run-time order detector
is on in debug builds and can be turned off or switched to log-only.

## Test

```sh
cargo test -p lockstep
```

Planned: loom model tests and stress tests (see `plan.md`).

## Limitations

- Locks outside the crate are not covered.
- Use one `levels!` list per program: locks of two lists cannot be nested.
- No `Condvar`: it takes a lock again when it wakes, which the order cannot check.
- A token belongs to a thread, so the locks do not fit `async` tasks.
- The lock-free types drop their values late, maybe on another thread or never.
- Not published (`publish = false`).

//! Model tests: loom runs each of them once for every order in which its threads can interleave,
//! and fails when they can wait for each other forever.
//!
//! They need `--cfg loom`, which makes lockstep use the locks of loom (see the README):
//!
//! ```sh
//! RUSTFLAGS="--cfg loom" cargo test -p lockstep --test loom
//! ```
#![cfg(loom)]

use std::mem::ManuallyDrop;
use std::panic::{catch_unwind, AssertUnwindSafe};
// Not the one of loom: it aborts when a model panics, and the models need no check of it.
use std::sync::Arc;

use lockstep::ordered::{MutexGroup, OrderedMutex, OrderedRwLock, RankedMutex, RootToken};
use loom::sync::Mutex;
use loom::thread;

lockstep::levels!(Config, Session, Cache);

fn root() -> RootToken {
    RootToken::take().expect("a new thread holds no root token")
}

/// Runs `body` in a model with two threads, which get 0 and 1, and waits for both.
fn two_threads<S, F>(shared: fn() -> S, body: F)
where
    S: Send + Sync + 'static,
    F: Fn(usize, &S) + Copy + Send + Sync + 'static,
{
    loom::model(move || {
        let shared = Arc::new(shared());
        let other = {
            let shared = Arc::clone(&shared);
            thread::spawn(move || body(1, &shared))
        };
        body(0, &shared);
        other.join().unwrap();
    });
}

/// Shows that these tests can fail: without an order, loom finds the deadlock.
#[test]
#[should_panic(expected = "deadlock")]
fn loom_finds_the_deadlock_of_plain_mutexes() {
    two_threads(
        || [Mutex::new(0), Mutex::new(0)],
        |thread, locks| {
            // Without `ManuallyDrop` the panic would drop it, which aborts outside the model.
            let first = ManuallyDrop::new(locks[thread].lock().unwrap());
            drop(locks[1 - thread].lock().unwrap());
            drop(ManuallyDrop::into_inner(first));
        },
    );
}

#[test]
fn levels_never_deadlock() {
    two_threads(
        || {
            (
                OrderedMutex::<Config, _>::new(0),
                OrderedMutex::<Session, _>::new(0),
            )
        },
        |_, (config, session)| {
            let mut root = root();
            {
                let (mut config, mut token) = config.lock(&mut root).unwrap();
                let (mut session, _token) = session.lock(&mut token).unwrap();
                *config += 1;
                *session += 1;
                assert_eq!(*config, *session, "both locks are held");
            }
            // A level may be skipped once the earlier lock is free.
            drop(session.lock(&mut root).unwrap());
        },
    );
}

#[test]
fn readers_and_writers_never_deadlock() {
    two_threads(
        || {
            (
                OrderedRwLock::<Config, _>::new(0),
                OrderedRwLock::<Session, _>::new(0),
            )
        },
        |thread, (config, session)| {
            let mut root = root();
            if thread == 0 {
                let (config, mut token) = config.read(&mut root).unwrap();
                let (mut session, _token) = session.write(&mut token).unwrap();
                *session += *config + 1;
            } else {
                let (mut config, mut token) = config.write(&mut root).unwrap();
                let (session, _token) = session.read(&mut token).unwrap();
                *config += *session + 1;
            }
        },
    );
}

#[test]
fn a_group_never_deadlocks_whatever_its_list_order() {
    two_threads(
        || {
            (
                OrderedMutex::<Config, _>::new(0),
                OrderedMutex::<Config, _>::new(0),
            )
        },
        |thread, (one, two)| {
            let listed = if thread == 0 { [one, two] } else { [two, one] };
            let group = MutexGroup::new(listed).unwrap();
            let mut root = root();
            let (mut values, _token) = group.lock(&mut root).unwrap();
            *values[0] += 1;
            *values[1] += 1;
            assert_eq!(*values[0], *values[1], "both locks are held");
        },
    );
}

#[test]
fn ranks_in_order_never_deadlock() {
    two_threads(
        || {
            (
                RankedMutex::<Cache, _>::new(1, 0),
                RankedMutex::<Cache, _>::new(2, 0),
            )
        },
        |_, (low, high)| {
            let mut root = root();
            let (mut low, mut token) = low.lock(&mut root).unwrap();
            let (mut high, _token) = high.lock(&mut token).unwrap();
            *low += 1;
            *high += 1;
            assert_eq!(*low, *high, "both locks are held");
        },
    );
}

/// The detector reports the wrong order in every interleaving, before the thread waits.
#[test]
fn ranks_out_of_order_are_reported_before_the_deadlock() {
    two_threads(
        || {
            [
                RankedMutex::<Cache, _>::new(1, 0),
                RankedMutex::<Cache, _>::new(2, 0),
            ]
        },
        |thread, locks| {
            let mut root = root();
            let (_first, mut token) = locks[thread].lock(&mut root).unwrap();
            let second = catch_unwind(AssertUnwindSafe(|| {
                drop(locks[1 - thread].lock(&mut token).unwrap());
            }));
            assert_eq!(second.is_err(), thread == 1, "only thread 1 goes down");
        },
    );
}

#[test]
fn each_thread_has_its_own_root_token() {
    two_threads(
        || OrderedMutex::<Config, _>::new(0),
        |_, config| {
            let mut root = root();
            {
                let (mut config, _token) = config.lock(&mut root).unwrap();
                *config += 1;
                assert!(RootToken::take().is_none(), "the thread holds a lock");
            }
            drop(root);
            assert!(RootToken::take().is_some(), "the token came back");
        },
    );
}

//! The detector from the outside, in the build this test was compiled for. CI runs the default;
//! `cargo test --release` with and without `--features detector` runs the other two.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::process::Command;
use std::sync::TryLockError;
use std::thread;

use lockstep::detect::{on_violation, OnViolation, ENABLED};
use lockstep::ordered::{OrderedMutex, RankedMutex, RootToken};

lockstep::levels!(Account, Record, Cache);

const LOG_CHILD: &str = "LOCKSTEP_TEST_LOG";

fn root() -> RootToken {
    RootToken::take().expect("the test thread holds no root token")
}

fn record(rank: u64) -> RankedMutex<Record, u64> {
    RankedMutex::new(rank, rank)
}

/// Takes the locks of `ranks` one after another, all held together, and adds up their values.
fn nest(root: &mut RootToken, ranks: [u64; 2]) -> u64 {
    let [first, second] = ranks.map(record);
    let (first, mut token) = first.lock(root).unwrap();
    let (second, _token) = second.lock(&mut token).unwrap();
    *first + *second
}

/// The message of the panic in `run`.
fn panic_message(run: impl FnOnce()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(run)).unwrap_err();
    payload.downcast_ref::<String>().unwrap().clone()
}

#[test]
fn the_detector_is_on_in_debug_builds_and_with_its_feature() {
    let expected = cfg!(debug_assertions) || cfg!(feature = "detector");
    assert_eq!(ENABLED, expected);
}

#[test]
fn ranks_may_rise_and_be_taken_again() {
    let mut root = root();
    assert_eq!(nest(&mut root, [1, 2]), 3);
    assert_eq!(nest(&mut root, [1, 2]), 3);
}

#[test]
fn a_lower_rank_is_reported_with_both_locks_and_the_thread() {
    if !ENABLED {
        return assert_eq!(nest(&mut root(), [2, 1]), 3);
    }
    let worker = thread::Builder::new().name("worker".to_owned());
    let message = worker
        .spawn(|| panic_message(|| _ = nest(&mut root(), [2, 1])))
        .unwrap()
        .join()
        .unwrap();
    assert!(message.contains("in thread `worker`"), "{message}");
    let (taken, held) = message.split_once(" is taken while ").unwrap();
    for (lock, rank) in [(taken, "rank 1 of"), (held, "rank 2 of")] {
        assert!(lock.contains(rank), "{message}");
        assert!(lock.contains("Record` ("), "{message}");
        assert!(lock.contains("detect.rs:"), "{message}");
    }
}

#[test]
fn one_lock_taken_twice_is_reported_and_not_waited_for() {
    if !ENABLED {
        return;
    }
    let lock = record(5);
    let mut root = root();
    let (_guard, mut token) = lock.lock(&mut root).unwrap();
    let message = panic_message(|| _ = lock.lock(&mut token));
    assert!(message.contains("rank 5"), "{message}");
}

#[test]
fn a_violation_leaves_the_thread_as_it_was() {
    if !ENABLED {
        return;
    }
    let (low, middle, high) = (record(1), record(2), record(3));
    let mut root = root();
    let (_middle, mut token) = middle.lock(&mut root).unwrap();
    panic_message(|| _ = low.lock(&mut token));
    assert!(!low.is_poisoned());
    let (high, _token) = high.lock(&mut token).unwrap();
    assert_eq!(*high, 3);
}

#[test]
fn a_rank_is_free_again_when_its_guard_or_its_attempt_is_gone() {
    let (low, high) = (record(1), record(2));
    let mut root = root();
    drop(high.lock(&mut root).unwrap());
    thread::scope(|scope| {
        let (_held, _token) = low.lock(&mut root).unwrap();
        let attempt = || {
            let mut root = RootToken::take().unwrap();
            assert!(matches!(
                low.try_lock(&mut root),
                Err(TryLockError::WouldBlock)
            ));
            // Rank 1 would still count as held if the failed attempt had left it behind.
            assert_eq!(nest(&mut root, [0, 1]), 1);
        };
        scope.spawn(attempt).join().unwrap();
    });
    assert_eq!(*low.try_lock(&mut root).unwrap().0, 1);
}

#[test]
fn a_guard_dropped_early_gives_back_its_own_rank() {
    let (low, high) = (record(1), record(4));
    let mut root = root();
    let (low, mut token) = low.lock(&mut root).unwrap();
    let (_high, mut token) = high.lock(&mut token).unwrap();
    drop(low);
    let below = record(3);
    if ENABLED {
        let message = panic_message(|| _ = below.lock(&mut token));
        assert!(message.contains("rank 4"), "{message}");
    }
    assert_eq!(*record(5).lock(&mut token).unwrap().0, 5);
}

#[test]
fn ranks_of_different_levels_are_not_compared() {
    let account = RankedMutex::<Account, _>::new(9, 1);
    let cache = OrderedMutex::<Cache, _>::new(3);
    let (low, high) = (record(1), record(2));
    let mut root = root();
    let (account, mut token) = account.lock(&mut root).unwrap();
    let (low, mut token) = low.lock(&mut token).unwrap();
    let (high, mut token) = high.lock(&mut token).unwrap();
    let (cache, _token) = cache.lock(&mut token).unwrap();
    assert_eq!(*account + *low + *high + *cache, 7);
}

#[test]
fn a_poisoned_lock_hands_out_its_guard_and_keeps_its_rank() {
    let lock = record(1);
    thread::scope(|scope| {
        let holder = scope.spawn(|| {
            let mut root = root();
            let (_guard, _token) = lock.lock(&mut root).unwrap();
            panic!("poison the lock");
        });
        assert!(holder.join().is_err());
    });
    let mut root = root();
    let (mut guard, mut token) = lock.lock(&mut root).unwrap_err().into_inner();
    *guard += 1;
    if ENABLED {
        panic_message(|| _ = record(0).lock(&mut token));
    }
    drop(guard);
    lock.clear_poison();
    assert_eq!(lock.into_inner().unwrap(), 2);
}

#[test]
fn log_mode_writes_a_line_for_each_violation_and_goes_on() {
    // The setting is for the whole process, so this test runs itself again in one of its own.
    if std::env::var_os(LOG_CHILD).is_some() {
        on_violation(OnViolation::Log);
        {
            let (high, low, middle) = (record(5), record(2), record(3));
            let mut root = root();
            let (_high, mut token) = high.lock(&mut root).unwrap();
            let (_low, mut token) = low.lock(&mut token).unwrap();
            // Above the lock taken last, but not above all of them.
            let (_middle, _token) = middle.lock(&mut token).unwrap();
        }
        on_violation(OnViolation::Panic);
        if ENABLED {
            panic_message(|| _ = nest(&mut root(), [2, 1]));
        }
        return;
    }
    let child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "log_mode_writes_a_line_for_each_violation_and_goes_on",
        ])
        .args(["--nocapture", "--test-threads=1"])
        .env(LOG_CHILD, "1")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&child.stderr);
    assert!(child.status.success(), "{stderr}");
    let lines = stderr
        .lines()
        .filter(|line| line.starts_with("lockstep: lock order violation in thread `"))
        .count();
    assert_eq!(lines, if ENABLED { 2 } else { 0 }, "{stderr}");
}

//! The ordered locks from the outside. Locking out of order is a compile error, which the
//! `compile_fail` examples in the docs of `lockstep::ordered` prove.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Barrier, TryLockError};
use std::thread;
use std::time::Duration;

use lockstep::ordered::{DuplicateLock, MutexGroup, OrderedMutex, OrderedRwLock, RootToken};

lockstep::levels!(Config, Session, Cache);

fn root() -> RootToken {
    RootToken::take().expect("the test thread holds no root token")
}

/// Panics while `lock` is held.
fn poison<T: Send>(lock: &OrderedMutex<Config, T>) {
    thread::scope(|scope| {
        let holder = scope.spawn(|| {
            let mut root = root();
            let _held = lock.lock(&mut root).unwrap();
            panic!("poison the lock");
        });
        assert!(holder.join().is_err());
    });
}

#[test]
fn a_thread_has_one_root_token_at_a_time() {
    let first = root();
    assert!(RootToken::take().is_none());
    thread::spawn(|| assert!(RootToken::take().is_some()))
        .join()
        .unwrap();
    assert!(RootToken::take().is_none());
    drop(first);
    assert!(RootToken::take().is_some());
}

#[test]
fn a_panic_gives_the_root_token_back() {
    let panicked = catch_unwind(|| {
        let _root = root();
        panic!("with the root token");
    });
    assert!(panicked.is_err());
    assert!(RootToken::take().is_some());
}

#[test]
fn locks_nest_in_order_and_may_skip_levels() {
    let config = OrderedMutex::<Config, _>::new(1);
    let session = OrderedRwLock::<Session, _>::new(2);
    let cache = OrderedMutex::<Cache, _>::new(3);
    let mut root = root();
    {
        let (config, mut token) = config.lock(&mut root).unwrap();
        let (mut session, mut token) = session.write(&mut token).unwrap();
        let (cache, _token) = cache.lock(&mut token).unwrap();
        *session = *config + *cache;
    }
    let (config, mut token) = config.lock(&mut root).unwrap();
    let (cache, _token) = cache.lock(&mut token).unwrap();
    assert_eq!((*config, *cache), (1, 3));
    assert_eq!(session.into_inner().unwrap(), 4);
}

#[test]
fn a_dropped_guard_gives_the_lock_and_the_token_back() {
    let config = OrderedMutex::<Config, _>::new(0);
    let mut root = root();
    for _ in 0..2 {
        let (mut guard, _token) = config.try_lock(&mut root).unwrap();
        *guard += 1;
    }
    assert_eq!(config.into_inner().unwrap(), 2);
}

#[test]
fn an_earlier_guard_may_go_first() {
    let config = OrderedMutex::<Config, _>::new(1);
    let session = OrderedMutex::<Session, _>::new(2);
    let mut root = root();
    let (first, mut token) = config.lock(&mut root).unwrap();
    let (second, _token) = session.lock(&mut token).unwrap();
    drop(first);
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut root = self::root();
            assert!(config.try_lock(&mut root).is_ok(), "released");
            assert!(
                matches!(session.try_lock(&mut root), Err(TryLockError::WouldBlock)),
                "still held"
            );
        });
    });
    assert_eq!(*second, 2);
}

#[test]
fn readers_share_and_a_writer_does_not() {
    let config = OrderedRwLock::<Config, _>::new(7);
    let both_read = Barrier::new(2);
    thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| {
                let mut root = root();
                let (value, _token) = config.read(&mut root).unwrap();
                // Passes only when both threads are here with their guards.
                both_read.wait();
                assert_eq!(*value, 7);
            });
        }
    });
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let mut root = root();
                for _ in 0..500 {
                    *config.write(&mut root).unwrap().0 += 1;
                }
            });
        }
    });
    assert_eq!(config.into_inner().unwrap(), 2007);
}

#[test]
fn a_mutex_poisons_as_std_does() {
    let config = OrderedMutex::<Config, _>::new(5);
    poison(&config);
    assert!(config.is_poisoned());

    let mut root = root();
    let error = config.lock(&mut root).unwrap_err();
    let (guard, token) = error.into_inner();
    assert_eq!(*guard, 5);
    drop((guard, token));
    assert!(matches!(
        config.try_lock(&mut root),
        Err(TryLockError::Poisoned(_))
    ));

    config.clear_poison();
    assert!(config.lock(&mut root).is_ok());
}

#[test]
fn a_writer_poisons_a_rwlock_and_a_reader_does_not() {
    let config = OrderedRwLock::<Config, _>::new(5);
    let mut root = root();
    let reader = catch_unwind(AssertUnwindSafe(|| {
        let _held = config.read(&mut root).unwrap();
        panic!("as a reader");
    }));
    assert!(reader.is_err() && !config.is_poisoned());

    let writer = catch_unwind(AssertUnwindSafe(|| {
        let _held = config.write(&mut root).unwrap();
        panic!("as a writer");
    }));
    assert!(writer.is_err() && config.is_poisoned());
    assert!(config.read(&mut root).is_err());
    assert!(config.write(&mut root).is_err());
}

#[test]
fn a_group_gives_its_guards_in_the_order_listed() {
    let locks: Vec<_> = (0..3).map(OrderedMutex::<Config, _>::new).collect();
    let mut root = root();
    let group = MutexGroup::new([&locks[2], &locks[0], &locks[1]]).unwrap();
    let (guards, _token) = group.lock(&mut root).unwrap();
    let values: Vec<i32> = guards.iter().map(|guard| **guard).collect();
    assert_eq!(values, [2, 0, 1]);
}

#[test]
fn a_group_refuses_a_lock_listed_twice() {
    let (one, two) = (
        OrderedMutex::<Config, _>::new(1),
        OrderedMutex::<Config, _>::new(2),
    );
    let error = MutexGroup::new([&one, &two, &one]).unwrap_err();
    assert_eq!(
        error,
        DuplicateLock {
            first: 0,
            second: 2
        }
    );
    assert_eq!(
        error.to_string(),
        "locks 0 and 2 of the group are the same lock"
    );
}

#[test]
fn a_group_takes_every_lock_or_none() {
    let locks: Vec<_> = (0..3).map(OrderedMutex::<Config, _>::new).collect();
    let group = MutexGroup::new(&locks).unwrap();
    for taken in 0..locks.len() {
        let mut root = root();
        let _held = locks[taken].lock(&mut root).unwrap();
        thread::scope(|scope| {
            scope.spawn(|| {
                let mut root = self::root();
                assert!(matches!(
                    group.try_lock(&mut root),
                    Err(TryLockError::WouldBlock)
                ));
                for (at, lock) in locks.iter().enumerate() {
                    assert_eq!(lock.try_lock(&mut root).is_ok(), at != taken, "lock {at}");
                }
            });
        });
    }
}

#[test]
fn a_group_with_a_poisoned_lock_still_holds_all() {
    let locks: Vec<_> = (0..3).map(OrderedMutex::<Config, _>::new).collect();
    poison(&locks[1]);
    let group = MutexGroup::new(&locks).unwrap();
    let mut root = root();
    let (guards, token) = group.lock(&mut root).unwrap_err().into_inner();
    let values: Vec<i32> = guards.iter().map(|guard| **guard).collect();
    assert_eq!(values, [0, 1, 2]);
    drop((guards, token));
    assert!(matches!(
        group.try_lock(&mut root),
        Err(TryLockError::Poisoned(_))
    ));
}

#[test]
fn a_group_takes_its_locks_by_address() {
    // In one array, so `locks[0]` has the lower address.
    let locks = [
        OrderedMutex::<Config, _>::new(0),
        OrderedMutex::<Config, _>::new(1),
    ];
    let mut root = root();
    let first = locks[0].lock(&mut root).unwrap();
    thread::scope(|scope| {
        let (ready, started) = std::sync::mpsc::channel();
        let locks = &locks;
        scope.spawn(move || {
            let mut root = self::root();
            let group = MutexGroup::new([&locks[1], &locks[0]]).unwrap();
            ready.send(()).unwrap();
            let _all = group.lock(&mut root).unwrap();
        });
        started.recv().unwrap();
        // Time to take `locks[1]`, which a group in the order listed would do before it waits.
        thread::sleep(Duration::from_millis(100));
        let free = scope
            .spawn(|| locks[1].try_lock(&mut self::root()).is_ok())
            .join();
        drop(first);
        assert!(free.unwrap(), "`locks[1]` was taken before `locks[0]`");
    });
}

#[test]
fn groups_listed_in_opposite_orders_do_not_wait_for_each_other() {
    let locks = Arc::new([
        OrderedMutex::<Config, _>::new(0),
        OrderedMutex::<Config, _>::new(0),
    ]);
    let start = Arc::new(Barrier::new(2));
    let (done, finished) = std::sync::mpsc::channel();
    for [first, second] in [[0, 1], [1, 0]] {
        let (locks, start, done) = (Arc::clone(&locks), Arc::clone(&start), done.clone());
        thread::spawn(move || {
            let mut root = root();
            start.wait();
            for _ in 0..20_000 {
                let group = MutexGroup::new([&locks[first], &locks[second]]).unwrap();
                let (mut guards, _token) = group.lock(&mut root).unwrap();
                for guard in &mut guards {
                    **guard += 1;
                }
            }
            done.send(()).unwrap();
        });
    }
    for _ in 0..2 {
        finished
            .recv_timeout(Duration::from_secs(60))
            .expect("both threads finish");
    }
    let mut root = root();
    for lock in locks.iter() {
        assert_eq!(*lock.lock(&mut root).unwrap().0, 40_000);
    }
}

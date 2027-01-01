//! Detection of ranks taken out of order.
//!
//! The levels of [`ordered`](crate::ordered) are known when the code is compiled. Locks of one
//! kind, such as one per record, share a level, and only the running program knows the order
//! between them. [`RankedMutex`](crate::ordered::RankedMutex) gives each such lock a rank, for
//! example the id of its record. This module remembers the ranks a thread holds and reports a lock
//! whose rank is not above all of them. The report names both locks, where they were taken and the
//! thread.
//!
//! The check happens before the thread waits, and it finds the wrong order the first time it is
//! used. No other thread has to be in the way at that moment.
//!
//! # When it runs
//!
//! | Build | Check |
//! | --- | --- |
//! | With debug assertions (`cargo build`, `cargo test`) | On |
//! | Release | Off: the locks work, and a wrong order can deadlock |
//! | Release with the `detector` feature | On |
//!
//! [`ENABLED`] says which one this build is. A violation panics, unless the program asks for a
//! line on standard error with [`on_violation`]:
//!
//! ```
//! use lockstep::detect::{on_violation, OnViolation};
//!
//! on_violation(OnViolation::Log);
//! ```

use std::cell::RefCell;
use std::fmt;
use std::marker::PhantomData;
use std::panic::Location;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::sync::per_thread;

/// Whether this build checks ranks: it has debug assertions or the `detector` feature.
pub const ENABLED: bool = cfg!(any(debug_assertions, feature = "detector"));

/// What happens when a thread takes a rank out of order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnViolation {
    /// The thread panics before it waits for the lock. This is the default.
    Panic,
    /// The program goes on and writes one line to standard error. The lock can then deadlock.
    Log,
}

static LOG_ONLY: AtomicBool = AtomicBool::new(false);

/// Sets what a violation does from now on, in every thread.
pub fn on_violation(action: OnViolation) {
    LOG_ONLY.store(action == OnViolation::Log, Ordering::Relaxed);
}

/// A lock that a thread holds or is about to take.
#[derive(Debug, Clone, Copy)]
struct Lock {
    level: &'static str,
    rank: u64,
    taken_at: &'static Location<'static>,
}

impl fmt::Display for Lock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            level,
            rank,
            taken_at,
        } = self;
        write!(f, "rank {rank} of `{level}` ({taken_at})")
    }
}

per_thread! {
    /// The ranked locks this thread holds, in the order it took them.
    static HELD: RefCell<Vec<Lock>> = const { RefCell::new(Vec::new()) }
}

/// The place of a held lock in the list of its thread. Dropping it takes the lock off the list.
pub(crate) struct HeldRank {
    /// The level and rank, or `None` when this build does not check. A thread can hold two locks
    /// of one rank only after a logged violation, and then it does not matter which one goes.
    lock: Option<(&'static str, u64)>,
    /// The list belongs to the thread.
    not_send: PhantomData<*mut ()>,
}

impl HeldRank {
    /// Checks `rank` against the locks of `level` the thread holds and adds it to them.
    ///
    /// Ranks of different levels are not compared. The tokens order those.
    #[track_caller]
    pub(crate) fn take(level: &'static str, rank: u64) -> Self {
        let mut held = Self {
            lock: None,
            not_send: PhantomData,
        };
        if !ENABLED {
            return held;
        }
        let lock = Lock {
            level,
            rank,
            taken_at: Location::caller(),
        };
        let highest = HELD.with(|locks| {
            let locks = locks.borrow();
            let same_level = locks.iter().filter(|held| held.level == level);
            same_level.copied().max_by_key(|held| held.rank)
        });
        if let Some(highest) = highest.filter(|highest| highest.rank >= rank) {
            report(lock, highest);
        }
        HELD.with(|locks| locks.borrow_mut().push(lock));
        held.lock = Some((level, rank));
        held
    }
}

impl Drop for HeldRank {
    fn drop(&mut self) {
        let Some((level, rank)) = self.lock else {
            return;
        };
        // The list is gone when a destructor runs this late in the thread's life.
        let _ = HELD.try_with(|locks| {
            let mut locks = locks.borrow_mut();
            if let Some(at) = locks
                .iter()
                .rposition(|held| held.level == level && held.rank == rank)
            {
                locks.remove(at);
            }
        });
    }
}

#[track_caller]
fn report(lock: Lock, held: Lock) {
    let thread = std::thread::current();
    let name = thread.name().unwrap_or("unnamed");
    let message = format!(
        "lock order violation in thread `{name}`: {lock} is taken while {held} is held; \
         take the lower rank first"
    );
    if LOG_ONLY.load(Ordering::Relaxed) {
        eprintln!("lockstep: {message}");
    } else {
        panic!("{message}");
    }
}

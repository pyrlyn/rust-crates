//! Several mutexes of one level, taken together.

use std::fmt;
use std::sync::{LockResult, PoisonError, TryLockError, TryLockResult};

use super::level::{After, Level};
use super::mutex::OrderedMutex;
use super::token::{Held, Token};
use crate::guard::MutexGuard;
use crate::sync::{self, Mutex};

/// Mutexes of one level that are taken at once.
///
/// Levels order locks of different kinds. Locks of one kind, such as one per account, share a
/// level, so a thread cannot take a second one after the first. A group takes them in the order of
/// their addresses, which is the same in every thread, whatever order they are listed in:
///
/// ```
/// use lockstep::ordered::{MutexGroup, OrderedMutex, RootToken};
///
/// lockstep::levels!(Account);
/// let from: OrderedMutex<Account, i64> = OrderedMutex::new(100);
/// let to: OrderedMutex<Account, i64> = OrderedMutex::new(0);
///
/// let mut root = RootToken::take().unwrap();
/// let group = MutexGroup::new([&from, &to]).unwrap();
/// let (mut accounts, _token) = group.lock(&mut root).unwrap();
/// *accounts[0] -= 30;
/// *accounts[1] += 30;
/// ```
pub struct MutexGroup<'locks, L: Level, T: ?Sized> {
    /// In the order the caller listed them, which is the order of the guards.
    locks: Vec<&'locks OrderedMutex<L, T>>,
    /// Positions in `locks`, sorted by address.
    by_address: Vec<usize>,
}

/// A group listed one lock twice. Its thread would wait for itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DuplicateLock {
    /// Where the lock is listed first.
    pub first: usize,
    /// Where it is listed again.
    pub second: usize,
}

impl fmt::Display for DuplicateLock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "locks {} and {} of the group are the same lock",
            self.first, self.second
        )
    }
}

impl std::error::Error for DuplicateLock {}

fn address<T: ?Sized>(lock: &T) -> *const () {
    std::ptr::from_ref(lock).cast()
}

impl<'locks, L: Level, T: ?Sized> MutexGroup<'locks, L, T> {
    /// A group of `locks`. Nothing is locked yet.
    ///
    /// # Errors
    ///
    /// Returns [`DuplicateLock`] when one lock is listed twice.
    pub fn new(
        locks: impl IntoIterator<Item = &'locks OrderedMutex<L, T>>,
    ) -> Result<Self, DuplicateLock> {
        let locks: Vec<_> = locks.into_iter().collect();
        let mut by_address: Vec<usize> = (0..locks.len()).collect();
        // Stable, so the two places of a lock listed twice stay in the caller's order.
        by_address.sort_by_key(|at| address(locks[*at]));
        for pair in by_address.windows(2) {
            if address(locks[pair[0]]) == address(locks[pair[1]]) {
                return Err(DuplicateLock {
                    first: pair[0],
                    second: pair[1],
                });
            }
        }
        Ok(Self { locks, by_address })
    }

    /// Waits for every lock of the group. The guards come in the order the locks were listed.
    ///
    /// # Errors
    ///
    /// Returns all guards and the token inside a [`PoisonError`] when a holder of one of the
    /// locks panicked. All locks are held then too.
    pub fn lock<'held, H: Held>(
        &'held self,
        held: &'held mut H,
    ) -> LockResult<(Vec<MutexGuard<'held, T>>, Token<'held, L>)>
    where
        L: After<H::Level>,
    {
        let _ = held;
        let taken = self.take(|lock| lock.lock().map_err(TryLockError::Poisoned));
        taken.map_err(|error| match error {
            TryLockError::Poisoned(poisoned) => poisoned,
            TryLockError::WouldBlock => unreachable!("`lock` waits"),
        })
    }

    /// Takes every lock of the group if all of them are free, and otherwise none.
    ///
    /// # Errors
    ///
    /// Returns [`TryLockError::WouldBlock`] when one of the locks is taken, and all guards and the
    /// token inside [`TryLockError::Poisoned`] when a holder of one of them panicked.
    pub fn try_lock<'held, H: Held>(
        &'held self,
        held: &'held mut H,
    ) -> TryLockResult<(Vec<MutexGuard<'held, T>>, Token<'held, L>)>
    where
        L: After<H::Level>,
    {
        let _ = held;
        self.take(Mutex::try_lock)
    }

    /// Takes the locks by address with `take_one`. Returning early drops the guards taken so far.
    fn take<'held>(
        &'held self,
        take_one: impl Fn(&'held Mutex<T>) -> TryLockResult<sync::MutexGuard<'held, T>>,
    ) -> TryLockResult<(Vec<MutexGuard<'held, T>>, Token<'held, L>)> {
        let mut poisoned = false;
        let mut guards: Vec<(usize, MutexGuard<'held, T>)> = Vec::with_capacity(self.locks.len());
        for at in &self.by_address {
            let guard = match take_one(self.locks[*at].plain()) {
                Ok(guard) => guard,
                Err(TryLockError::Poisoned(error)) => {
                    poisoned = true;
                    error.into_inner()
                }
                Err(TryLockError::WouldBlock) => return Err(TryLockError::WouldBlock),
            };
            guards.push((*at, MutexGuard(guard)));
        }
        guards.sort_by_key(|(at, _)| *at);
        let guards = guards.into_iter().map(|(_, guard)| guard).collect();
        if poisoned {
            Err(PoisonError::new((guards, Token::new())).into())
        } else {
            Ok((guards, Token::new()))
        }
    }
}

impl<L: Level, T: ?Sized> fmt::Debug for MutexGroup<'_, L, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MutexGroup")
            .field("locks", &self.locks.len())
            .finish()
    }
}

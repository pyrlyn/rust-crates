//! Mutexes of one level with an order known only at run time.

use std::fmt;
use std::ops::{Deref, DerefMut};
use std::sync::{LockResult, PoisonError, TryLockError, TryLockResult};

use super::level::{AtOrAfter, Level};
use super::mutex::OrderedMutex;
use super::token::{Held, Token};
use crate::detect::HeldRank;
use crate::guard::MutexGuard;
use crate::sync::{self, const_lock_fn};

/// A [`Mutex`](std::sync::Mutex) of level `L` with a rank, for locks whose order depends on data.
///
/// A thread that holds one may take another of the same level if its rank is higher. The compiler
/// cannot check that, so the [detector](crate::detect) does when the program runs. Levels are
/// checked at compile time as for [`OrderedMutex`], and locks of a level without a rank come before
/// those with one. Use a [`MutexGroup`](super::MutexGroup)
/// instead when all locks are known at one place: it needs no check at run time.
///
/// ```
/// use lockstep::ordered::{RankedMutex, RootToken};
///
/// lockstep::levels!(Record);
/// // The rank is the id of the record.
/// let parent: RankedMutex<Record, i64> = RankedMutex::new(7, 100);
/// let child: RankedMutex<Record, i64> = RankedMutex::new(12, 0);
///
/// let mut root = RootToken::take().unwrap();
/// let (mut parent, mut token) = parent.lock(&mut root).unwrap();
/// let (mut child, _token) = child.lock(&mut token).unwrap();
/// *parent -= 30;
/// *child += 30;
/// ```
///
/// The other way round panics, when the detector is on:
///
/// ```no_run
/// use lockstep::ordered::{RankedMutex, RootToken};
///
/// lockstep::levels!(Record);
/// let parent: RankedMutex<Record, i64> = RankedMutex::new(7, 100);
/// let child: RankedMutex<Record, i64> = RankedMutex::new(12, 0);
///
/// let mut root = RootToken::take().unwrap();
/// let (_child, mut token) = child.lock(&mut root).unwrap();
/// let (_parent, _token) = parent.lock(&mut token).unwrap();
/// ```
///
/// A lock of an earlier level does not compile:
///
/// ```compile_fail,E0277
/// use lockstep::ordered::{OrderedMutex, RankedMutex, RootToken};
///
/// lockstep::levels!(Record, Cache);
/// let record: RankedMutex<Record, i64> = RankedMutex::new(7, 100);
/// let cache: OrderedMutex<Cache, i64> = OrderedMutex::new(0);
///
/// let mut root = RootToken::take().unwrap();
/// let (_cache, mut token) = cache.lock(&mut root).unwrap();
/// let (_record, _token) = record.lock(&mut token).unwrap();
/// ```
pub struct RankedMutex<L: Level, T: ?Sized> {
    rank: u64,
    inner: OrderedMutex<L, T>,
}

impl<L: Level, T> RankedMutex<L, T> {
    const_lock_fn! {
        /// An unlocked mutex holding `value`. Locks that one thread takes together need different
        /// ranks.
        pub const fn new(rank: u64, value: T) -> Self {
            Self {
                rank,
                inner: OrderedMutex::new(value),
            }
        }
    }

    /// The value, without locking: an owned mutex is not shared.
    ///
    /// # Errors
    ///
    /// Returns the value inside a [`PoisonError`] when a holder of the lock panicked.
    pub fn into_inner(self) -> LockResult<T> {
        self.inner.into_inner()
    }
}

impl<L: Level, T: ?Sized> RankedMutex<L, T> {
    /// The rank given to [`new`](Self::new).
    #[must_use]
    pub const fn rank(&self) -> u64 {
        self.rank
    }

    /// Waits for the lock. `held` must be at level `L` or before it; it is borrowed until the
    /// guard and the returned token are gone.
    ///
    /// # Panics
    ///
    /// Panics when the thread holds a lock of level `L` whose rank is not below this one, if the
    /// [detector](crate::detect) is on and set to panic. Locking one mutex twice is such a case.
    ///
    /// # Errors
    ///
    /// Returns the guard and token inside a [`PoisonError`] when a holder of the lock panicked.
    #[track_caller]
    pub fn lock<'held, H: Held>(
        &'held self,
        held: &'held mut H,
    ) -> LockResult<(RankedMutexGuard<'held, T>, Token<'held, L>)>
    where
        L: AtOrAfter<H::Level>,
    {
        let _ = held;
        let rank = self.take_rank();
        match self.inner.plain().lock() {
            Ok(guard) => Ok((RankedMutexGuard::new(guard, rank), Token::new())),
            Err(poisoned) => Err(PoisonError::new((
                RankedMutexGuard::new(poisoned.into_inner(), rank),
                Token::new(),
            ))),
        }
    }

    /// Takes the lock if it is free. Level and rank are checked as for [`lock`](Self::lock).
    ///
    /// # Panics
    ///
    /// Panics as [`lock`](Self::lock) does.
    ///
    /// # Errors
    ///
    /// Returns [`TryLockError::WouldBlock`] when the lock is taken, and the guard and token inside
    /// [`TryLockError::Poisoned`] when a holder of the lock panicked.
    #[track_caller]
    pub fn try_lock<'held, H: Held>(
        &'held self,
        held: &'held mut H,
    ) -> TryLockResult<(RankedMutexGuard<'held, T>, Token<'held, L>)>
    where
        L: AtOrAfter<H::Level>,
    {
        let _ = held;
        let rank = self.take_rank();
        match self.inner.plain().try_lock() {
            Ok(guard) => Ok((RankedMutexGuard::new(guard, rank), Token::new())),
            Err(TryLockError::WouldBlock) => Err(TryLockError::WouldBlock),
            Err(TryLockError::Poisoned(poisoned)) => Err(PoisonError::new((
                RankedMutexGuard::new(poisoned.into_inner(), rank),
                Token::new(),
            ))
            .into()),
        }
    }

    /// Whether a holder of the lock panicked.
    pub fn is_poisoned(&self) -> bool {
        self.inner.is_poisoned()
    }

    /// Ends the poisoned state, once the value is known to be good again.
    pub fn clear_poison(&self) {
        self.inner.clear_poison();
    }

    #[track_caller]
    fn take_rank(&self) -> HeldRank {
        HeldRank::take(std::any::type_name::<L>(), self.rank)
    }
}

impl<L: Level, T: ?Sized + fmt::Debug> fmt::Debug for RankedMutex<L, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RankedMutex")
            .field("rank", &self.rank)
            .field("inner", &&self.inner)
            .finish()
    }
}

/// Exclusive access to the value of a [`RankedMutex`].
#[must_use = "the lock is released as soon as the guard is dropped"]
pub struct RankedMutexGuard<'held, T: ?Sized> {
    guard: MutexGuard<'held, T>,
    _rank: HeldRank,
}

impl<'held, T: ?Sized> RankedMutexGuard<'held, T> {
    fn new(guard: sync::MutexGuard<'held, T>, rank: HeldRank) -> Self {
        Self {
            guard: MutexGuard(guard),
            _rank: rank,
        }
    }
}

impl<T: ?Sized> Deref for RankedMutexGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.guard
    }
}

impl<T: ?Sized> DerefMut for RankedMutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.guard
    }
}

impl<T: ?Sized + fmt::Debug> fmt::Debug for RankedMutexGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.guard, f)
    }
}

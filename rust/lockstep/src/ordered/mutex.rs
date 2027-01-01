//! A mutex that belongs to a level.

use std::fmt;
use std::marker::PhantomData;
use std::sync::{LockResult, PoisonError, TryLockError, TryLockResult};

use super::level::{After, Level};
use super::token::{Held, Token};
use crate::guard::MutexGuard;
#[cfg(loom)]
use crate::sync::Poison as _;
use crate::sync::{const_lock_fn, Mutex};

/// A [`Mutex`](std::sync::Mutex) of level `L`.
///
/// It poisons as the `std` mutex does: a panic while the lock is held makes later calls return
/// the guard and its token inside a [`PoisonError`].
pub struct OrderedMutex<L: Level, T: ?Sized> {
    level: PhantomData<fn() -> L>,
    inner: Mutex<T>,
}

impl<L: Level, T> OrderedMutex<L, T> {
    const_lock_fn! {
        /// An unlocked mutex holding `value`.
        pub const fn new(value: T) -> Self {
            Self {
                level: PhantomData,
                inner: Mutex::new(value),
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

impl<L: Level, T: ?Sized> OrderedMutex<L, T> {
    /// Waits for the lock. `held` must be at a level before `L`; it is borrowed until the guard
    /// and the returned token are gone.
    ///
    /// ```compile_fail,E0499
    /// use lockstep::ordered::{OrderedMutex, RootToken};
    ///
    /// lockstep::levels!(Config);
    /// let first: OrderedMutex<Config, u32> = OrderedMutex::new(1);
    /// let second: OrderedMutex<Config, u32> = OrderedMutex::new(2);
    /// let mut root = RootToken::take().unwrap();
    /// let (one, _) = first.lock(&mut root).unwrap();
    /// let (two, _) = second.lock(&mut root).unwrap();
    /// drop((one, two));
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the guard and token inside a [`PoisonError`] when a holder of the lock panicked.
    pub fn lock<'held, H: Held>(
        &'held self,
        held: &'held mut H,
    ) -> LockResult<(MutexGuard<'held, T>, Token<'held, L>)>
    where
        L: After<H::Level>,
    {
        let _ = held;
        match self.inner.lock() {
            Ok(guard) => Ok((MutexGuard(guard), Token::new())),
            Err(poisoned) => Err(PoisonError::new((
                MutexGuard(poisoned.into_inner()),
                Token::new(),
            ))),
        }
    }

    /// Takes the lock if it is free. The order applies as for [`lock`](Self::lock): a lock taken
    /// out of order without waiting still makes other threads wait for it.
    ///
    /// # Errors
    ///
    /// Returns [`TryLockError::WouldBlock`] when the lock is taken, and the guard and token inside
    /// [`TryLockError::Poisoned`] when a holder of the lock panicked.
    pub fn try_lock<'held, H: Held>(
        &'held self,
        held: &'held mut H,
    ) -> TryLockResult<(MutexGuard<'held, T>, Token<'held, L>)>
    where
        L: After<H::Level>,
    {
        let _ = held;
        match self.inner.try_lock() {
            Ok(guard) => Ok((MutexGuard(guard), Token::new())),
            Err(TryLockError::WouldBlock) => Err(TryLockError::WouldBlock),
            Err(TryLockError::Poisoned(poisoned)) => Err(TryLockError::Poisoned(PoisonError::new(
                (MutexGuard(poisoned.into_inner()), Token::new()),
            ))),
        }
    }

    /// The value, without locking: an exclusive reference is not shared.
    ///
    /// # Errors
    ///
    /// Returns the reference inside a [`PoisonError`] when a holder of the lock panicked.
    pub fn get_mut(&mut self) -> LockResult<&mut T> {
        self.inner.get_mut()
    }

    /// Whether a holder of the lock panicked.
    pub fn is_poisoned(&self) -> bool {
        self.inner.is_poisoned()
    }

    /// Ends the poisoned state, once the value is known to be good again.
    pub fn clear_poison(&self) {
        self.inner.clear_poison();
    }

    /// The plain mutex, for a group that checks the order itself.
    pub(super) fn plain(&self) -> &Mutex<T> {
        &self.inner
    }
}

impl<L: Level, T: Default> Default for OrderedMutex<L, T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<L: Level, T: ?Sized + fmt::Debug> fmt::Debug for OrderedMutex<L, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.inner, f)
    }
}

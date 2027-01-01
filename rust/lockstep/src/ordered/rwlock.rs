//! A reader-writer lock that belongs to a level.

use std::fmt;
use std::marker::PhantomData;
use std::sync::{LockResult, PoisonError};

use super::level::{After, Level};
use super::token::{Held, Token};
use crate::guard::{RwLockReadGuard, RwLockWriteGuard};
#[cfg(loom)]
use crate::sync::Poison as _;
use crate::sync::{const_lock_fn, RwLock};

/// A [`RwLock`](std::sync::RwLock) of level `L`.
///
/// Reading and writing follow the same order. A reader therefore cannot become a writer, or read
/// a second time, while it holds its guard, which are the two ways a thread can wait for itself:
///
/// ```compile_fail,E0277
/// use lockstep::ordered::{OrderedRwLock, RootToken};
///
/// lockstep::levels!(Config, Session);
/// let session: OrderedRwLock<Session, u32> = OrderedRwLock::new(1);
/// let mut root = RootToken::take().unwrap();
/// let (read, mut token) = session.read(&mut root).unwrap();
/// let (write, _token) = session.write(&mut token).unwrap();
/// # drop((read, write));
/// ```
pub struct OrderedRwLock<L: Level, T: ?Sized> {
    level: PhantomData<fn() -> L>,
    inner: RwLock<T>,
}

impl<L: Level, T> OrderedRwLock<L, T> {
    const_lock_fn! {
        /// An unlocked lock holding `value`.
        pub const fn new(value: T) -> Self {
            Self {
                level: PhantomData,
                inner: RwLock::new(value),
            }
        }
    }

    /// The value, without locking: an owned lock is not shared.
    ///
    /// # Errors
    ///
    /// Returns the value inside a [`PoisonError`] when a writer panicked.
    pub fn into_inner(self) -> LockResult<T> {
        self.inner.into_inner()
    }
}

impl<L: Level, T: ?Sized> OrderedRwLock<L, T> {
    /// Waits for shared access. `held` must be at a level before `L`; it is borrowed until the
    /// guard and the returned token are gone.
    ///
    /// # Errors
    ///
    /// Returns the guard and token inside a [`PoisonError`] when a writer panicked.
    pub fn read<'held, H: Held>(
        &'held self,
        held: &'held mut H,
    ) -> LockResult<(RwLockReadGuard<'held, T>, Token<'held, L>)>
    where
        L: After<H::Level>,
    {
        let _ = held;
        match self.inner.read() {
            Ok(guard) => Ok((RwLockReadGuard(guard), Token::new())),
            Err(poisoned) => Err(PoisonError::new((
                RwLockReadGuard(poisoned.into_inner()),
                Token::new(),
            ))),
        }
    }

    /// Waits for exclusive access, under the same rule as [`read`](Self::read).
    ///
    /// # Errors
    ///
    /// Returns the guard and token inside a [`PoisonError`] when a writer panicked.
    pub fn write<'held, H: Held>(
        &'held self,
        held: &'held mut H,
    ) -> LockResult<(RwLockWriteGuard<'held, T>, Token<'held, L>)>
    where
        L: After<H::Level>,
    {
        let _ = held;
        match self.inner.write() {
            Ok(guard) => Ok((RwLockWriteGuard(guard), Token::new())),
            Err(poisoned) => Err(PoisonError::new((
                RwLockWriteGuard(poisoned.into_inner()),
                Token::new(),
            ))),
        }
    }

    /// The value, without locking: an exclusive reference is not shared.
    ///
    /// # Errors
    ///
    /// Returns the reference inside a [`PoisonError`] when a writer panicked.
    pub fn get_mut(&mut self) -> LockResult<&mut T> {
        self.inner.get_mut()
    }

    /// Whether a writer panicked.
    pub fn is_poisoned(&self) -> bool {
        self.inner.is_poisoned()
    }

    /// Ends the poisoned state, once the value is known to be good again.
    pub fn clear_poison(&self) {
        self.inner.clear_poison();
    }
}

impl<L: Level, T: Default> Default for OrderedRwLock<L, T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<L: Level, T: ?Sized + fmt::Debug> fmt::Debug for OrderedRwLock<L, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.inner, f)
    }
}

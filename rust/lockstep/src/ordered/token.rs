//! Tokens: proof of the highest level a thread holds.

use std::cell::Cell;
use std::marker::PhantomData;

use super::level::{Level, Unlocked};
use crate::sync::per_thread;

per_thread! {
    static ROOT_TAKEN: Cell<bool> = const { Cell::new(false) }
}

mod sealed {
    pub trait Sealed {}
}

/// A token that locks can be taken with: [`RootToken`] or [`Token`].
///
/// Taking a lock borrows the token mutably for as long as the guard lives, so the same token
/// cannot take a second lock in that time. The token that comes with the guard can.
pub trait Held: sealed::Sealed {
    /// The highest level held when this token can be used.
    type Level: Level;
}

/// The token of a thread that holds no lock. A thread has one at a time.
///
/// Take it once near the top of a thread and pass it down. A function that could take its own
/// while its caller holds a lock would escape the order, so the second one is refused:
///
/// ```
/// use lockstep::ordered::RootToken;
///
/// let root = RootToken::take();
/// assert!(root.is_some());
/// assert!(RootToken::take().is_none());
/// assert!(RootToken::take().is_none(), "asking does not change that");
/// drop(root);
/// assert!(RootToken::take().is_some());
/// ```
///
/// It stays on its thread:
///
/// ```compile_fail,E0277
/// let root = lockstep::ordered::RootToken::take().unwrap();
/// std::thread::spawn(move || drop(root));
/// ```
#[derive(Debug)]
pub struct RootToken {
    not_send: PhantomData<*mut ()>,
}

impl RootToken {
    /// The root token of this thread, or `None` while it exists already.
    #[must_use]
    pub fn take() -> Option<Self> {
        if ROOT_TAKEN.with(|taken| taken.replace(true)) {
            // No token may be made here: dropping it would clear the flag.
            return None;
        }
        Some(Self {
            not_send: PhantomData,
        })
    }
}

impl Drop for RootToken {
    fn drop(&mut self) {
        // The flag is gone when a destructor runs this late in the thread's life, and then
        // `take` can no longer be called either.
        let _ = ROOT_TAKEN.try_with(|taken| taken.set(false));
    }
}

impl sealed::Sealed for RootToken {}

impl Held for RootToken {
    type Level = Unlocked;
}

/// Proof that the thread holds a lock of level `L` and none after it.
///
/// It comes with the guard of that lock and borrows the token the lock was taken with.
///
/// ```compile_fail,E0277
/// use lockstep::ordered::{OrderedMutex, RootToken};
///
/// lockstep::levels!(Config);
/// let config: OrderedMutex<Config, u32> = OrderedMutex::new(1);
/// let mut root = RootToken::take().unwrap();
/// let (_guard, token) = config.lock(&mut root).unwrap();
/// std::thread::scope(|scope| {
///     scope.spawn(move || drop(token));
/// });
/// ```
#[derive(Debug)]
pub struct Token<'held, L: Level> {
    held: PhantomData<&'held mut ()>,
    level: PhantomData<fn() -> L>,
    not_send: PhantomData<*mut ()>,
}

impl<L: Level> Token<'_, L> {
    /// Only for a lock of level `L` that was just taken, with the lifetime of its guard.
    pub(super) fn new() -> Self {
        Self {
            held: PhantomData,
            level: PhantomData,
            not_send: PhantomData,
        }
    }
}

impl<L: Level> sealed::Sealed for Token<'_, L> {}

impl<L: Level> Held for Token<'_, L> {
    type Level = L;
}

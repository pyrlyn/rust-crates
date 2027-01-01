//! Guards.
//!
//! A guard borrows its lock and the token the lock was taken with, so that token is free again
//! only when the guard is gone. Guards are not `Send`: a lock is released on the thread that took
//! it.
//!
//! They wrap the guards of `std` and do not hand them out, because
//! [`Condvar::wait`](std::sync::Condvar::wait) takes the lock a second time when it wakes. A
//! thread that took a later lock in between would then wait for an earlier one, against the order.
//!
//! A guard given to [`std::mem::forget`] ends the borrow but never the lock. Taking that lock again
//! then waits forever, as with `std`.

use std::fmt;
use std::ops::{Deref, DerefMut};

macro_rules! guard {
    ($(#[$attribute:meta])* $name:ident) => {
        $(#[$attribute])*
        #[must_use = "the lock is released as soon as the guard is dropped"]
        pub struct $name<'held, T: ?Sized>(pub(crate) crate::sync::$name<'held, T>);

        impl<T: ?Sized> Deref for $name<'_, T> {
            type Target = T;

            fn deref(&self) -> &T {
                &self.0
            }
        }

        impl<T: ?Sized + fmt::Debug> fmt::Debug for $name<'_, T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Debug::fmt(&**self, f)
            }
        }

        impl<T: ?Sized + fmt::Display> fmt::Display for $name<'_, T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&**self, f)
            }
        }
    };
}

guard! {
    /// Exclusive access to the value of an [`OrderedMutex`](crate::ordered::OrderedMutex).
    MutexGuard
}
guard! {
    /// Shared access to the value of an [`OrderedRwLock`](crate::ordered::OrderedRwLock).
    RwLockReadGuard
}
guard! {
    /// Exclusive access to the value of an [`OrderedRwLock`](crate::ordered::OrderedRwLock).
    RwLockWriteGuard
}

impl<T: ?Sized> DerefMut for MutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

impl<T: ?Sized> DerefMut for RwLockWriteGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

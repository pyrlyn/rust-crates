//! The locks and thread-local storage that this crate is built on: those of `std`, or those of
//! [loom](https://docs.rs/loom) when it is compiled with `--cfg loom`.
//!
//! Loom runs a test once for each order in which its threads can interleave. It sees only its own
//! types, so the model tests in `tests/loom.rs` need this crate to use them.

#[cfg(loom)]
pub(crate) use loom::sync::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
#[cfg(not(loom))]
pub(crate) use std::sync::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// The methods about poisoning that the loom locks lack. A panic ends a model, so its locks are
/// never poisoned.
#[cfg(loom)]
pub(crate) trait Poison {
    fn is_poisoned(&self) -> bool {
        false
    }

    fn clear_poison(&self) {}
}

#[cfg(loom)]
impl<T: ?Sized> Poison for Mutex<T> {}

#[cfg(loom)]
impl<T: ?Sized> Poison for RwLock<T> {}

/// A `const fn` that makes a lock. The loom locks cannot be made in a constant, so it is a plain
/// function with them.
macro_rules! const_lock_fn {
    ($(#[$attribute:meta])* pub const fn $($function:tt)*) => {
        #[cfg(not(loom))]
        $(#[$attribute])*
        pub const fn $($function)*

        #[cfg(loom)]
        $(#[$attribute])*
        pub fn $($function)*
    };
}
pub(crate) use const_lock_fn;

/// One static of [`std::thread_local!`]. All threads of a model share one real thread, so loom has
/// its own macro, which does not know `const`.
macro_rules! per_thread {
    ($(#[$attribute:meta])* static $name:ident: $type:ty = const $init:block) => {
        #[cfg(not(loom))]
        std::thread_local! {
            $(#[$attribute])*
            static $name: $type = const $init;
        }

        #[cfg(loom)]
        loom::thread_local! {
            $(#[$attribute])*
            static $name: $type = $init;
        }
    };
}
pub(crate) use per_thread;

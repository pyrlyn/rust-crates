//! A value taken out of a lock-free structure.

use std::fmt;
use std::ops::Deref;

use sdd::{LinkedEntry, Shared};

/// A value taken out of a [`Queue`](super::Queue) or a [`Stack`](super::Stack).
///
/// Only this handle reaches the value. It lends the value, and the value is dropped some time
/// after the handle (see [`lockfree`](crate::lockfree)).
#[must_use = "the value is out of the structure"]
pub struct Popped<T>(pub(super) Shared<LinkedEntry<T>>);

impl<T> Deref for Popped<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: fmt::Debug> fmt::Debug for Popped<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

impl<T: fmt::Display> fmt::Display for Popped<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&**self, f)
    }
}

//! Lock-free structures.
//!
//! A value that only moves from one thread to another needs no lock: put it into a [`Queue`] or a
//! [`Stack`]. No call waits for another thread, so these types have no level and need no token.
//! They can be used while any lock is held.
//!
//! ```
//! use lockstep::lockfree::Queue;
//!
//! let jobs = Queue::new();
//! std::thread::scope(|scope| {
//!     scope.spawn(|| jobs.push("index"));
//! });
//! assert_eq!(*jobs.pop().unwrap(), "index");
//! assert!(jobs.pop().is_none());
//! ```
//!
//! Both wrap the types of [`sdd`], because this crate forbids `unsafe` (see `docs/research.md`).
//!
//! # Values
//!
//! A thread may still look at an entry while another one takes it out. The memory of an entry is
//! therefore freed later, and with it the value is dropped later, maybe on another thread, or never
//! when the program ends first. This has three consequences:
//!
//! - [`Popped`] lends the value and does not give it away. Clone the value to keep it, or put an
//!   [`Arc`](std::sync::Arc) into the structure when a clone is expensive.
//! - Values must be `Send` and `'static`, and `Sync` too for a structure that threads share.
//! - Do not rely on `Drop` of a value, for example to close a connection at once.

mod containers;
mod popped;

pub use containers::{Queue, Stack};
pub use popped::Popped;

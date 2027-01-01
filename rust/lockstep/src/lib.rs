//! Locks that cannot deadlock.
//!
//! Lockstep aims to make deadlocks impossible in two ways:
//!
//! - **One global lock order.** Every lock has a level. A thread may only
//!   acquire a lock whose level is above every level it already holds. With
//!   a single order no cycle of waiting threads can form. The order is
//!   checked at compile time by [`ordered`]. Ranks known only at run time are
//!   checked by [`detect`] in debug builds and, with the `detector` feature, in
//!   release builds.
//! - **Lock-free structures.** Where a lock is not needed at all, the queue and the
//!   stack in [`lockfree`] remove the problem entirely.
//!
//! The guarantee holds only if **all** locking goes through this crate. A
//! single `std::sync::Mutex` or `parking_lot` lock taken outside it is
//! invisible to the order, and the order can break. The clippy config in `clippy/`
//! rejects such locks; the README says how to enable it.
//!
//! What is left to do is in `plan.md`.

pub mod detect;
pub mod guard;
pub mod lockfree;
pub mod ordered;
mod sync;

#[cfg(test)]
mod testing;

/// Runs the example of the README.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

//! Ordered locks.
//!
//! Levels are marker types, generated from one ordered list by [`levels!`](crate::levels). Each
//! lock belongs to a level, and taking it needs a token that says which level the thread holds
//! now. The token must be for an earlier level, or the code does not compile.
//!
//! ```
//! use lockstep::ordered::{OrderedMutex, RootToken};
//!
//! lockstep::levels!(Config, Session);
//!
//! let config: OrderedMutex<Config, u32> = OrderedMutex::new(1);
//! let session: OrderedMutex<Session, u32> = OrderedMutex::new(2);
//!
//! let mut root = RootToken::take().expect("this thread holds no root token yet");
//! let (config, mut token) = config.lock(&mut root).unwrap();
//! let (session, _token) = session.lock(&mut token).unwrap();
//! assert_eq!(*config + *session, 3);
//! ```
//!
//! The other order does not compile:
//!
//! ```compile_fail,E0277
//! use lockstep::ordered::{OrderedMutex, RootToken};
//!
//! lockstep::levels!(Config, Session, Cache);
//!
//! let session: OrderedMutex<Session, u32> = OrderedMutex::new(2);
//! let cache: OrderedMutex<Cache, u32> = OrderedMutex::new(3);
//!
//! let mut root = RootToken::take().unwrap();
//! let (cache, mut token) = cache.lock(&mut root).unwrap();
//! let (session, _token) = session.lock(&mut token).unwrap();
//! # drop((session, cache));
//! ```
//!
//! Const generic levels were rejected because their check fails only at `cargo build` (see
//! `docs/research.md`).

mod group;
mod level;
mod mutex;
mod ranked;
mod rwlock;
mod token;

pub use group::{DuplicateLock, MutexGroup};
pub use level::{After, AtOrAfter, Level, Unlocked};
pub use mutex::OrderedMutex;
pub use ranked::{RankedMutex, RankedMutexGuard};
pub use rwlock::OrderedRwLock;
pub use token::{Held, RootToken, Token};

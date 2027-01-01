//! Lock levels and the order between them.

/// The level of a lock: a marker type declared with [`levels!`](crate::levels).
pub trait Level: 'static {}

/// `Self` comes after `Earlier` in the global order, so a thread holding a lock of level
/// `Earlier` may take one of level `Self`.
///
/// Only [`levels!`](crate::levels) should implement this. It derives every pair from one list, so
/// the relation has no cycle; an implementation written by hand can create one, and with it a
/// deadlock the compiler no longer sees.
#[diagnostic::on_unimplemented(
    message = "a lock of level `{Self}` cannot be taken while the thread is at level `{Earlier}`",
    label = "`{Self}` does not come after `{Earlier}`",
    note = "take the locks in the order of the `levels!` list, or several of one level with `MutexGroup`"
)]
pub trait After<Earlier: Level>: Level {}

/// `Self` is `Earlier` or comes after it, so a thread at level `Earlier` may take a
/// [`RankedMutex`](super::RankedMutex) of level `Self`.
///
/// Only [`levels!`](crate::levels) should implement this, as with [`After`].
#[diagnostic::on_unimplemented(
    message = "a lock of level `{Self}` cannot be taken while the thread is at level `{Earlier}`",
    label = "`{Self}` is neither `{Earlier}` nor after it",
    note = "take the locks in the order of the `levels!` list"
)]
pub trait AtOrAfter<Earlier: Level>: Level {}

/// The level of a thread that holds no lock. Every other level comes after it.
#[derive(Debug)]
pub enum Unlocked {}

impl Level for Unlocked {}

/// Declares the lock levels of a program, first to last, as marker types.
///
/// One list fixes the whole order: every level comes after all the levels written before it.
/// Levels from two lists have no order between them, so their locks cannot be nested. Use one
/// list per program.
///
/// ```
/// lockstep::levels! {
///     /// Settings, taken first.
///     pub Config,
///     pub(crate) Session,
///     Cache,
/// }
///
/// fn nests<A: lockstep::ordered::Level, B: lockstep::ordered::After<A>>() {}
/// nests::<Config, Session>();
/// nests::<Config, Cache>();
/// nests::<Session, Cache>();
/// ```
///
/// A level does not come after itself:
///
/// ```compile_fail,E0277
/// lockstep::levels!(Config);
///
/// fn nests<A: lockstep::ordered::Level, B: lockstep::ordered::After<A>>() {}
/// nests::<Config, Config>();
/// ```
#[macro_export]
macro_rules! levels {
    (@order) => {};
    (@order $first:ident $($later:ident)*) => {
        impl $crate::ordered::After<$crate::ordered::Unlocked> for $first {}
        impl $crate::ordered::AtOrAfter<$crate::ordered::Unlocked> for $first {}
        impl $crate::ordered::AtOrAfter<$first> for $first {}
        $(
            impl $crate::ordered::After<$first> for $later {}
            impl $crate::ordered::AtOrAfter<$first> for $later {}
        )*
        $crate::levels!(@order $($later)*);
    };
    ($($(#[$attribute:meta])* $visibility:vis $level:ident),+ $(,)?) => {
        $(
            $(#[$attribute])*
            #[derive(Debug)]
            $visibility enum $level {}
            impl $crate::ordered::Level for $level {}
        )+
        $crate::levels!(@order $($level)+);
    };
}

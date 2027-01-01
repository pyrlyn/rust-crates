//! The queue and the stack. They differ in the type they wrap and in the order of their values.

use std::fmt;

use super::Popped;

macro_rules! container {
    ($(#[$attribute:meta])* $name:ident) => {
        $(#[$attribute])*
        pub struct $name<T>(sdd::$name<T>);

        impl<T> $name<T> {
            /// A structure without values.
            #[must_use]
            pub fn new() -> Self {
                Self(sdd::$name::new())
            }

            /// Takes the next value out, or returns `None` when there is none.
            pub fn pop(&self) -> Option<Popped<T>> {
                self.0.pop().map(Popped)
            }

            /// Whether there is no value at this moment. Another thread can change that at once.
            #[must_use]
            pub fn is_empty(&self) -> bool {
                self.0.is_empty()
            }
        }

        impl<T: Send + 'static> $name<T> {
            /// Adds `value`.
            pub fn push(&self, value: T) {
                self.0.push(value);
            }
        }

        impl<T> Default for $name<T> {
            fn default() -> Self {
                Self::new()
            }
        }

        impl<T: Send + 'static> FromIterator<T> for $name<T> {
            /// Pushes the values in the order of the iterator.
            fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
                Self(values.into_iter().collect())
            }
        }

        impl<T> fmt::Debug for $name<T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_struct(stringify!($name))
                    .field("is_empty", &self.is_empty())
                    .finish()
            }
        }
    };
}

container! {
    /// A queue that threads share without a lock. The value pushed first comes out first.
    ///
    /// ```
    /// use lockstep::lockfree::Queue;
    ///
    /// let queue: Queue<u32> = [1, 2].into_iter().collect();
    /// queue.push(3);
    /// assert_eq!(*queue.pop().unwrap(), 1);
    /// assert_eq!(*queue.pop().unwrap(), 2);
    /// ```
    Queue
}
container! {
    /// A stack that threads share without a lock. The value pushed last comes out first.
    ///
    /// ```
    /// use lockstep::lockfree::Stack;
    ///
    /// let stack: Stack<u32> = [1, 2].into_iter().collect();
    /// stack.push(3);
    /// assert_eq!(*stack.pop().unwrap(), 3);
    /// assert_eq!(*stack.pop().unwrap(), 2);
    /// ```
    Stack
}

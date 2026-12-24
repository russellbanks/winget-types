mod path;
mod set;
mod string;
mod vec;

pub use path::BoundedPath;
pub use set::BoundedSet;
pub use string::BoundedString;
use thiserror::Error;
pub use vec::BoundedVec;

/// The error returned when a [`BoundedSet`] or a [`BoundedVec`] would have more items than its
/// maximum.
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[error("list must not have more than {max} items")]
pub struct TooManyItemsError {
    max: usize,
}

impl TooManyItemsError {
    /// Returns the maximum number of items in the list.
    #[must_use]
    #[inline]
    pub const fn max(&self) -> usize {
        self.max
    }
}

/// The error returned when a value isn't a valid [`BoundedString`] or [`BoundedPath`].
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum LengthError {
    #[error("value must not be empty")]
    Empty,
    #[error("value must not have more than {max} characters but has {count}")]
    TooLong {
        /// The maximum number of characters.
        max: usize,
        /// The number of characters that the value has.
        count: usize,
    },
}

impl LengthError {
    /// Checks that `value` has from 1 to `max` characters.
    fn check(value: &str, max: usize) -> Result<(), Self> {
        if value.is_empty() {
            return Err(Self::Empty);
        }

        let count = value.chars().count();
        if count > max {
            return Err(Self::TooLong { max, count });
        }

        Ok(())
    }
}

mod set;
mod vec;

pub use set::BoundedSet;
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

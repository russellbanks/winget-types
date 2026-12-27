use alloc::vec::{self, Vec};
use core::{
    ops::{Deref, DerefMut},
    slice,
};

use super::TooManyItemsError;

/// A [`Vec`] with at most `MAX` items, for a list that the manifest schema limits.
///
/// It dereferences to a slice, so its items can be read, changed and sorted in place. Only
/// [`push`](Self::push) can add an item, and it returns an error if the list is full.
///
/// # Examples
///
/// An array is converted with [`From`], which checks its length when it's compiled. Anything else
/// is converted with [`TryFrom`] or [`try_from_iter`](Self::try_from_iter).
///
/// ```
/// use winget_types::{BoundedVec, TooManyItemsError};
///
/// let mut list = BoundedVec::<_, 3>::from([2, 1]);
///
/// list.push(3)?;
/// list.sort_unstable();
/// assert_eq!(*list, [1, 2, 3]);
///
/// assert!(list.push(4).is_err());
/// assert!(BoundedVec::<_, 3>::try_from(vec![1, 2, 3, 4]).is_err());
/// # Ok::<(), TooManyItemsError>(())
/// ```
///
/// An array that's too long doesn't compile:
///
/// ```compile_fail
/// use winget_types::BoundedVec;
///
/// let list = BoundedVec::<_, 1>::from([1, 2]);
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[repr(transparent)]
pub struct BoundedVec<T, const MAX: usize>(Vec<T>);

impl<T, const MAX: usize> BoundedVec<T, MAX> {
    /// The maximum number of items in the list.
    pub const MAX_ITEMS: usize = MAX;

    /// Creates an empty list.
    #[must_use]
    #[inline]
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// Creates a list from a [`Vec`] without checking how many items it has.
    ///
    /// # Safety
    ///
    /// The `Vec` must not have more than `MAX` items.
    #[must_use]
    #[inline]
    pub const unsafe fn new_unchecked(items: Vec<T>) -> Self {
        Self(items)
    }

    /// Creates a list from the items of an iterator.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if there are more than `MAX` items.
    pub fn try_from_iter<I: IntoIterator<Item = T>>(items: I) -> Result<Self, TooManyItemsError> {
        let mut list = Self::new();
        for item in items {
            list.push(item)?;
        }
        Ok(list)
    }

    /// Returns the items as a slice.
    #[must_use]
    #[inline]
    pub const fn as_slice(&self) -> &[T] {
        self.0.as_slice()
    }

    /// Returns the [`Vec`], consuming the `BoundedVec`.
    #[must_use]
    #[inline]
    pub fn into_inner(self) -> Vec<T> {
        self.0
    }

    /// Returns the number of items in the list.
    #[must_use]
    #[inline]
    pub const fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns `true` if the list has no items.
    #[must_use]
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Adds an item to the end of the list.
    ///
    /// # Errors
    ///
    /// Returns an `Err` and leaves the list unchanged if it already has `MAX` items.
    pub fn push(&mut self, item: T) -> Result<(), TooManyItemsError> {
        if self.len() >= MAX {
            return Err(TooManyItemsError { max: MAX });
        }

        self.0.push(item);
        Ok(())
    }

    /// Removes and returns the last item, or `None` if the list is empty.
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        self.0.pop()
    }

    /// Removes and returns the item at `index`, moving the items after it down.
    ///
    /// # Panics
    ///
    /// Panics if `index` is out of bounds, like [`Vec::remove`].
    #[inline]
    #[track_caller]
    pub fn remove(&mut self, index: usize) -> T {
        self.0.remove(index)
    }

    /// Keeps only the items that `keep` returns `true` for.
    pub fn retain<F: FnMut(&T) -> bool>(&mut self, keep: F) {
        self.0.retain(keep);
    }

    /// Removes items that are equal to the one before them, like [`Vec::dedup`].
    pub fn dedup(&mut self)
    where
        T: PartialEq,
    {
        self.0.dedup();
    }

    /// Removes all items.
    #[inline]
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

// Not derived, as that would need `T: Default`
impl<T, const MAX: usize> Default for BoundedVec<T, MAX> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

// The target is a slice rather than a `Vec`, as `Vec::push` could take the list over its limit
impl<T, const MAX: usize> Deref for BoundedVec<T, MAX> {
    type Target = [T];

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T, const MAX: usize> DerefMut for BoundedVec<T, MAX> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T, const MAX: usize, const N: usize> From<[T; N]> for BoundedVec<T, MAX> {
    /// Creates a list from an array, which fails to compile if the array has more than `MAX`
    /// items.
    fn from(items: [T; N]) -> Self {
        const { assert!(N <= MAX, "the array has more items than the list's maximum") };

        Self(Vec::from(items))
    }
}

impl<T, const MAX: usize> TryFrom<Vec<T>> for BoundedVec<T, MAX> {
    type Error = TooManyItemsError;

    fn try_from(items: Vec<T>) -> Result<Self, Self::Error> {
        if items.len() > MAX {
            return Err(TooManyItemsError { max: MAX });
        }

        Ok(Self(items))
    }
}

impl<T, const MAX: usize> From<BoundedVec<T, MAX>> for Vec<T> {
    #[inline]
    fn from(list: BoundedVec<T, MAX>) -> Self {
        list.0
    }
}

impl<T, const MAX: usize> IntoIterator for BoundedVec<T, MAX> {
    type Item = T;

    type IntoIter = vec::IntoIter<T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'list, T, const MAX: usize> IntoIterator for &'list BoundedVec<T, MAX> {
    type Item = &'list T;

    type IntoIter = slice::Iter<'list, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'list, T, const MAX: usize> IntoIterator for &'list mut BoundedVec<T, MAX> {
    type Item = &'list mut T;

    type IntoIter = slice::IterMut<'list, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter_mut()
    }
}

#[cfg(feature = "serde")]
impl<'de, T, const MAX: usize> serde::Deserialize<'de> for BoundedVec<T, MAX>
where
    T: serde::Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::Error;

        Self::try_from(Vec::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::BoundedVec;
    use crate::TooManyItemsError;

    #[test]
    fn push_up_to_max() {
        let mut list = BoundedVec::<_, 2>::new();

        assert_eq!(list.push(1), Ok(()));
        assert_eq!(list.push(1), Ok(()));
        assert_eq!(list.push(1), Err(TooManyItemsError { max: 2 }));
        assert_eq!(*list, [1, 1]);
    }

    #[test]
    fn push_after_remove() {
        let mut list = BoundedVec::<_, 2>::from([1, 2]);

        assert_eq!(list.remove(0), 1);
        assert_eq!(list.push(3), Ok(()));
        assert_eq!(*list, [2, 3]);
    }

    #[test]
    fn try_from_vec_and_iter() {
        assert!(BoundedVec::<_, 2>::try_from(vec![1, 2]).is_ok());
        assert_eq!(
            BoundedVec::<_, 2>::try_from(vec![1, 2, 3]).map_err(TooManyItemsError::max),
            Err(2)
        );
        assert!(BoundedVec::<_, 2>::try_from_iter(0..2).is_ok());
        assert!(BoundedVec::<_, 2>::try_from_iter(0..).is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde() {
        use alloc::string::ToString;

        let list = serde_yaml::from_str::<BoundedVec<u8, 2>>("- 2\n- 1\n").unwrap();
        assert_eq!(serde_yaml::to_string(&list).unwrap(), "- 2\n- 1\n");

        let error = serde_yaml::from_str::<BoundedVec<u8, 2>>("- 1\n- 2\n- 3\n").unwrap_err();
        assert!(
            error
                .to_string()
                .contains("list must not have more than 2 items"),
            "{error}"
        );
    }
}

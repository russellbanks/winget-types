use alloc::collections::{BTreeSet, btree_set};
use core::{borrow::Borrow, ops::Deref};

use super::TooManyItemsError;

/// A [`BTreeSet`] with at most `MAX` items, for a list that the manifest schema limits.
///
/// It dereferences to a [`BTreeSet`] for reading. Only [`insert`](Self::insert) can add an item,
/// and it returns an error if the set is full. The limit is on the number of unique items, so
/// repeated items count once.
///
/// # Examples
///
/// An array is converted with [`From`], which checks its length when it's compiled. Anything else
/// is converted with [`TryFrom`] or [`try_from_iter`](Self::try_from_iter).
///
/// ```
/// use winget_types::{BoundedSet, TooManyItemsError};
///
/// let mut set = BoundedSet::<_, 3>::from(["a", "b"]);
///
/// assert_eq!(set.insert("c"), Ok(true));
/// assert!(set.insert("d").is_err());
/// assert_eq!(set.len(), 3);
///
/// assert!(BoundedSet::<_, 3>::try_from_iter(1..=4).is_err());
/// ```
///
/// An array that's too long doesn't compile:
///
/// ```compile_fail
/// use winget_types::BoundedSet;
///
/// let set = BoundedSet::<_, 1>::from(["a", "b"]);
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[repr(transparent)]
pub struct BoundedSet<T, const MAX: usize>(BTreeSet<T>);

impl<T, const MAX: usize> BoundedSet<T, MAX> {
    /// The maximum number of items in the set.
    pub const MAX_ITEMS: usize = MAX;

    /// Creates an empty set.
    #[must_use]
    #[inline]
    pub const fn new() -> Self {
        Self(BTreeSet::new())
    }

    /// Creates a set from a [`BTreeSet`] without checking how many items it has.
    ///
    /// # Safety
    ///
    /// The set must not have more than `MAX` items.
    #[must_use]
    #[inline]
    pub const unsafe fn new_unchecked(items: BTreeSet<T>) -> Self {
        Self(items)
    }

    /// Returns the [`BTreeSet`].
    #[must_use]
    #[inline]
    pub const fn as_inner(&self) -> &BTreeSet<T> {
        &self.0
    }

    /// Returns the [`BTreeSet`], consuming the `BoundedSet`.
    #[must_use]
    #[inline]
    pub fn into_inner(self) -> BTreeSet<T> {
        self.0
    }

    /// Returns the number of items in the set.
    #[must_use]
    #[inline]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns `true` if the set has no items.
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Removes all items.
    #[inline]
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

impl<T: Ord, const MAX: usize> BoundedSet<T, MAX> {
    /// Creates a set from the unique items of an iterator.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if there are more than `MAX` unique items.
    pub fn try_from_iter<I: IntoIterator<Item = T>>(items: I) -> Result<Self, TooManyItemsError> {
        let mut set = Self::new();
        for item in items {
            set.insert(item)?;
        }
        Ok(set)
    }

    /// Adds an item. Returns whether it was newly added, like [`BTreeSet::insert`].
    ///
    /// # Errors
    ///
    /// Returns an `Err` and leaves the set unchanged if it already has `MAX` other items.
    pub fn insert(&mut self, item: T) -> Result<bool, TooManyItemsError> {
        if self.len() >= MAX && !self.0.contains(&item) {
            return Err(TooManyItemsError { max: MAX });
        }

        Ok(self.0.insert(item))
    }

    /// Removes an item. Returns whether it was present.
    pub fn remove<Q>(&mut self, item: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.0.remove(item)
    }

    /// Keeps only the items that `keep` returns `true` for.
    pub fn retain<F: FnMut(&T) -> bool>(&mut self, keep: F) {
        self.0.retain(keep);
    }
}

// Not derived, as that would need `T: Default`
impl<T, const MAX: usize> Default for BoundedSet<T, MAX> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

// There's no `DerefMut`, as `BTreeSet::insert` could take the set over its limit
impl<T, const MAX: usize> Deref for BoundedSet<T, MAX> {
    type Target = BTreeSet<T>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Ord, const MAX: usize, const N: usize> From<[T; N]> for BoundedSet<T, MAX> {
    /// Creates a set from an array, which fails to compile if the array has more than `MAX` items.
    fn from(items: [T; N]) -> Self {
        const { assert!(N <= MAX, "the array has more items than the set's maximum") };

        Self(BTreeSet::from(items))
    }
}

impl<T, const MAX: usize> TryFrom<BTreeSet<T>> for BoundedSet<T, MAX> {
    type Error = TooManyItemsError;

    fn try_from(items: BTreeSet<T>) -> Result<Self, Self::Error> {
        if items.len() > MAX {
            return Err(TooManyItemsError { max: MAX });
        }

        Ok(Self(items))
    }
}

impl<T, const MAX: usize> From<BoundedSet<T, MAX>> for BTreeSet<T> {
    #[inline]
    fn from(set: BoundedSet<T, MAX>) -> Self {
        set.0
    }
}

impl<T, const MAX: usize> IntoIterator for BoundedSet<T, MAX> {
    type Item = T;

    type IntoIter = btree_set::IntoIter<T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'set, T, const MAX: usize> IntoIterator for &'set BoundedSet<T, MAX> {
    type Item = &'set T;

    type IntoIter = btree_set::Iter<'set, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

#[cfg(feature = "serde")]
impl<'de, T, const MAX: usize> serde::Deserialize<'de> for BoundedSet<T, MAX>
where
    T: serde::Deserialize<'de> + Ord,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::Error;

        Self::try_from(BTreeSet::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeSet;

    use super::BoundedSet;
    use crate::TooManyItemsError;

    #[test]
    fn insert_up_to_max() {
        let mut set = BoundedSet::<_, 2>::new();

        assert_eq!(set.insert(1), Ok(true));
        assert_eq!(set.insert(2), Ok(true));
        assert_eq!(set.insert(3), Err(TooManyItemsError { max: 2 }));
        assert_eq!(set, BoundedSet::from([1, 2]));
    }

    #[test]
    fn insert_existing_item_when_full() {
        let mut set = BoundedSet::<_, 2>::from([1, 2]);

        assert_eq!(set.insert(2), Ok(false));
    }

    #[test]
    fn insert_after_remove() {
        let mut set = BoundedSet::<_, 2>::from([1, 2]);

        assert!(set.remove(&1));
        assert_eq!(set.insert(3), Ok(true));
    }

    #[test]
    fn only_unique_items_count() {
        assert_eq!(
            BoundedSet::<_, 2>::try_from_iter([1, 2, 1, 2]),
            Ok(BoundedSet::from([1, 2]))
        );
        assert!(BoundedSet::<_, 2>::try_from_iter([1, 2, 3]).is_err());
    }

    #[test]
    fn try_from_btree_set() {
        assert!(BoundedSet::<_, 2>::try_from(BTreeSet::from([1, 2])).is_ok());
        assert_eq!(
            BoundedSet::<_, 2>::try_from(BTreeSet::from([1, 2, 3])).map_err(TooManyItemsError::max),
            Err(2)
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde() {
        use alloc::string::ToString;

        let set = serde_yaml::from_str::<BoundedSet<u8, 2>>("- 2\n- 1\n- 2\n").unwrap();
        assert_eq!(serde_yaml::to_string(&set).unwrap(), "- 1\n- 2\n");

        let error = serde_yaml::from_str::<BoundedSet<u8, 2>>("- 1\n- 2\n- 3\n").unwrap_err();
        assert!(
            error
                .to_string()
                .contains("list must not have more than 2 items"),
            "{error}"
        );
    }
}

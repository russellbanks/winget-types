mod apps_and_features_entry;
mod display_version;

use alloc::vec::{self, Vec};
use core::slice;

pub use apps_and_features_entry::{
    AppsAndFeaturesEntry, AppsAndFeaturesPublisher, DisplayName, ProductCode, UpgradeCode,
};
pub use display_version::{DisplayVersion, DisplayVersionError};

use crate::{BoundedVec, TooManyItemsError};

/// The [`AppsAndFeaturesEntry`] values of an installer.
#[derive(Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct AppsAndFeaturesEntries(BoundedVec<AppsAndFeaturesEntry, 128>);

impl AppsAndFeaturesEntries {
    /// The maximum number of entries, including empty ones.
    pub const MAX_ITEMS: usize = BoundedVec::<AppsAndFeaturesEntry, 128>::MAX_ITEMS;

    /// Constructs a new, empty `AppsAndFeaturesEntries`.
    ///
    /// The collection will not allocate until elements are pushed onto it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::AppsAndFeaturesEntries;
    /// let mut apps_and_features_entries = AppsAndFeaturesEntries::new();
    /// ```
    #[must_use]
    #[inline]
    pub const fn new() -> Self {
        Self(BoundedVec::new())
    }

    /// Consumes `self`, returning the inner `Vec<AppsAndFeaturesEntry>`.
    #[must_use]
    #[inline]
    pub fn into_inner(self) -> Vec<AppsAndFeaturesEntry> {
        self.0.into_inner()
    }

    /// Creates a new `AppsAndFeaturesEntries` from an iterator of [`AppsAndFeaturesEntry`].
    ///
    /// # Errors
    ///
    /// Returns an `Err` if there are more than 128 entries.
    pub fn try_from_iter<I>(entries: I) -> Result<Self, TooManyItemsError>
    where
        I: IntoIterator<Item = AppsAndFeaturesEntry>,
    {
        BoundedVec::try_from_iter(entries).map(Self)
    }

    /// Appends an [`AppsAndFeaturesEntry`] to the back of the apps and features entries.
    ///
    /// # Errors
    ///
    /// Returns an `Err` and leaves the entries unchanged if there are already 128 entries.
    #[inline]
    pub fn push(&mut self, entry: AppsAndFeaturesEntry) -> Result<(), TooManyItemsError> {
        self.0.push(entry)
    }

    /// Clears the apps and features entries, removing all values.
    ///
    /// Note that this method has no effect on the allocated capacity of the apps and features
    /// entries.
    #[inline]
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Returns the number of non-empty [`AppsAndFeaturesEntry`] in the apps and features entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0
            .iter()
            .filter(|apps_and_features_entry| !apps_and_features_entry.is_empty())
            .count()
    }

    /// Returns `true` if there are no apps and features entries or all of the apps and features
    /// entries are empty.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::{AppsAndFeaturesEntries, AppsAndFeaturesEntry};
    /// let mut apps_and_features_entries = AppsAndFeaturesEntries::new();
    /// assert!(apps_and_features_entries.is_empty());
    ///
    /// apps_and_features_entries.push(AppsAndFeaturesEntry::default())?;
    /// assert!(apps_and_features_entries.is_empty());
    ///
    /// apps_and_features_entries.push(AppsAndFeaturesEntry {
    ///     publisher: Some("Microsoft".parse()?),
    ///     ..AppsAndFeaturesEntry::default()
    /// })?;
    /// assert!(!apps_and_features_entries.is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(AppsAndFeaturesEntry::is_empty)
    }

    /// Returns an iterator over the apps and features entries.
    ///
    /// The iterator yields all items from start to end.
    #[inline]
    pub fn iter(&self) -> slice::Iter<'_, AppsAndFeaturesEntry> {
        self.into_iter()
    }

    /// Returns an iterator that allows modifying each apps and features entry.
    ///
    /// The iterator yields all items from start to end.
    #[inline]
    pub fn iter_mut(&mut self) -> slice::IterMut<'_, AppsAndFeaturesEntry> {
        self.into_iter()
    }
}

impl<const N: usize> From<[AppsAndFeaturesEntry; N]> for AppsAndFeaturesEntries {
    /// Creates a new `AppsAndFeaturesEntries` from an array, which fails to compile if the array
    /// has more than 128 entries.
    #[inline]
    fn from(entries: [AppsAndFeaturesEntry; N]) -> Self {
        Self(entries.into())
    }
}

impl TryFrom<Vec<AppsAndFeaturesEntry>> for AppsAndFeaturesEntries {
    type Error = TooManyItemsError;

    #[inline]
    fn try_from(entries: Vec<AppsAndFeaturesEntry>) -> Result<Self, Self::Error> {
        entries.try_into().map(Self)
    }
}

impl From<AppsAndFeaturesEntry> for AppsAndFeaturesEntries {
    /// Creates a new `AppsAndFeaturesEntries` from a single `AppsAndFeaturesEntry`.
    #[inline]
    fn from(entry: AppsAndFeaturesEntry) -> Self {
        Self([entry].into())
    }
}

impl IntoIterator for AppsAndFeaturesEntries {
    type Item = AppsAndFeaturesEntry;

    type IntoIter = vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a AppsAndFeaturesEntries {
    type Item = &'a AppsAndFeaturesEntry;

    type IntoIter = slice::Iter<'a, AppsAndFeaturesEntry>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a mut AppsAndFeaturesEntries {
    type Item = &'a mut AppsAndFeaturesEntry;

    type IntoIter = slice::IterMut<'a, AppsAndFeaturesEntry>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter_mut()
    }
}

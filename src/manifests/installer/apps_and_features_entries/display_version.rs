use core::{fmt, str::FromStr};

use thiserror::Error;

use crate::Version;

/// The version of a package as it appears in Apps and Features.
///
/// Unlike a [`PackageVersion`](crate::PackageVersion), it can have any characters. Display versions
/// compare the way WinGet compares versions.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "Version"))]
#[repr(transparent)]
pub struct DisplayVersion(Version);

/// The error returned when a value isn't a valid [`DisplayVersion`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[non_exhaustive]
pub enum DisplayVersionError {
    #[error("display version must not be empty")]
    Empty,
    #[error(
        "display version must not have more than {} characters but has {_0}",
        DisplayVersion::MAX_CHAR_LENGTH
    )]
    TooLong(usize),
}

impl DisplayVersion {
    /// The maximum number of characters in a [`DisplayVersion`].
    pub const MAX_CHAR_LENGTH: usize = 128;

    /// Creates a new `DisplayVersion` from any type that implements `AsRef<str>`, trimming the
    /// whitespace around it.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the trimmed version is empty or more than 128 characters long.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::DisplayVersion;
    /// # use winget_types::installer::DisplayVersionError;
    ///
    /// # fn main() -> Result<(), DisplayVersionError>  {
    /// let version = DisplayVersion::new("1.9 (64-bit)")?;
    ///
    /// assert_eq!(version.as_str(), "1.9 (64-bit)");
    /// assert!(version < DisplayVersion::new("1.10")?);
    /// # Ok(())
    /// # }
    /// ```
    pub fn new<T: AsRef<str>>(version: T) -> Result<Self, DisplayVersionError> {
        Self::try_from(Version::new(version))
    }

    /// Creates a new `DisplayVersion` from any type that implements `AsRef<str>` without checking
    /// its validity.
    ///
    /// # Safety
    ///
    /// The trimmed version must not be empty or more than 128 characters long.
    #[must_use]
    #[inline]
    pub unsafe fn new_unchecked<T: AsRef<str>>(version: T) -> Self {
        Self(Version::new(version))
    }

    /// Extracts a string slice containing the entire `DisplayVersion`.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Extracts the inner `Version`.
    #[must_use]
    #[inline]
    pub const fn inner(&self) -> &Version {
        &self.0
    }
}

impl AsRef<str> for DisplayVersion {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for DisplayVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for DisplayVersion {
    type Err = DisplayVersionError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl TryFrom<Version> for DisplayVersion {
    type Error = DisplayVersionError;

    fn try_from(value: Version) -> Result<Self, Self::Error> {
        match value.as_str().chars().count() {
            0 => Err(DisplayVersionError::Empty),
            count if count > Self::MAX_CHAR_LENGTH => Err(DisplayVersionError::TooLong(count)),
            _ => Ok(Self(value)),
        }
    }
}

/// Deserializes an optional `DisplayVersion`, or `None` if it's empty or only whitespace.
///
/// The schema allows a display version that's only whitespace, but nothing is left of it once it's
/// trimmed.
#[cfg(feature = "serde")]
pub(super) fn deserialize_blank_as_none<'de, D>(
    deserializer: D,
) -> Result<Option<DisplayVersion>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    crate::utils::deserialize_empty_as_none::<_, Version>(deserializer)?
        .filter(|version| !version.as_str().is_empty())
        .map(DisplayVersion::try_from)
        .transpose()
        .map_err(serde::de::Error::custom)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{DisplayVersion, DisplayVersionError};

    #[rstest]
    fn empty(#[values("", " ")] version: &str) {
        assert_eq!(
            DisplayVersion::new(version),
            Err(DisplayVersionError::Empty)
        );
    }

    #[test]
    fn max_length() {
        assert!(DisplayVersion::new("1".repeat(128)).is_ok());
        assert_eq!(
            DisplayVersion::new("1".repeat(129)),
            Err(DisplayVersionError::TooLong(129))
        );
    }
}

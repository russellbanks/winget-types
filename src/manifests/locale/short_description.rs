use alloc::string::String;
use core::{fmt, str::FromStr};

use thiserror::Error;

/// A short description of a package.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "String"))]
#[repr(transparent)]
pub struct ShortDescription(String);

/// The error returned when a value isn't a valid [`ShortDescription`].
#[derive(Debug, Error, Eq, PartialEq)]
#[non_exhaustive]
pub enum ShortDescriptionError {
    #[error(
        "short description must have at least {} characters but has {_0}",
        ShortDescription::MIN_CHAR_LENGTH
    )]
    TooShort(usize),
    #[error(
        "short description must not have more than {} characters but has {_0}",
        ShortDescription::MAX_CHAR_LENGTH
    )]
    TooLong(usize),
}

impl ShortDescription {
    /// The minimum number of characters in a [`ShortDescription`].
    pub const MIN_CHAR_LENGTH: usize = 3;
    /// The maximum number of characters in a [`ShortDescription`].
    pub const MAX_CHAR_LENGTH: usize = 256;

    /// Creates a new `ShortDescription` from any type that implements `AsRef<str>` and
    /// `Into<CompactString>`.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the short description is less than 3 characters long or more than 256 characters
    /// long.
    pub fn new<T: AsRef<str> + Into<String>>(
        short_description: T,
    ) -> Result<Self, ShortDescriptionError> {
        match short_description.as_ref().chars().count() {
            count if count < Self::MIN_CHAR_LENGTH => Err(ShortDescriptionError::TooShort(count)),
            count if count > Self::MAX_CHAR_LENGTH => Err(ShortDescriptionError::TooLong(count)),
            _ => Ok(Self(short_description.into())),
        }
    }

    /// Creates a new `ShortDescription` from any type that implements `Into<String>` without
    /// checking its validity.
    ///
    /// # Safety
    ///
    /// The short description must not be less than 3 characters long or more than 256 characters
    /// long.
    #[must_use]
    #[inline]
    pub unsafe fn new_unchecked<T: Into<String>>(short_description: T) -> Self {
        Self(short_description.into())
    }

    /// Extracts a string slice containing the entire `ShortDescription`.
    #[must_use]
    #[inline]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl AsRef<str> for ShortDescription {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Default for ShortDescription {
    fn default() -> Self {
        // SAFETY: `Short description` is greater than 3 characters
        unsafe { Self::new_unchecked("Short description") }
    }
}

impl fmt::Display for ShortDescription {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for ShortDescription {
    type Err = ShortDescriptionError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl TryFrom<String> for ShortDescription {
    type Error = ShortDescriptionError;

    #[inline]
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{ShortDescription, ShortDescriptionError};

    #[rstest]
    #[case("")]
    #[case("a")]
    #[case("ab")]
    fn too_short(#[case] short_description: &str) {
        assert_eq!(
            ShortDescription::new(short_description),
            Err(ShortDescriptionError::TooShort(
                short_description.chars().count()
            ))
        );
    }

    #[test]
    fn min_length() {
        assert!(ShortDescription::new("abc").is_ok());
    }

    #[test]
    fn max_length() {
        // Characters, not bytes, are counted
        let short_description = "🦀".repeat(ShortDescription::MAX_CHAR_LENGTH);
        assert!(ShortDescription::new(&*short_description).is_ok());

        let short_description = "a".repeat(ShortDescription::MAX_CHAR_LENGTH + 1);
        assert_eq!(
            ShortDescription::new(short_description),
            Err(ShortDescriptionError::TooLong(
                ShortDescription::MAX_CHAR_LENGTH + 1
            ))
        );
    }
}

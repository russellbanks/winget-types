use core::{fmt, ops::Deref, str::FromStr};

use compact_str::CompactString;
use thiserror::Error;

use super::{Tag, TagError};

/// The most common term that users search for the package by, such as `vscode`.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "CompactString"))]
#[repr(transparent)]
pub struct Moniker(Tag);

/// The error returned when a value isn't a valid [`Moniker`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[non_exhaustive]
pub enum MonikerError {
    #[error("moniker must not be empty")]
    Empty,
    #[error(
        "moniker must not have more than {} characters but has {_0}",
        Moniker::MAX_CHAR_LENGTH
    )]
    TooLong(usize),
}

impl Moniker {
    /// The maximum number of characters in a [`Moniker`].
    pub const MAX_CHAR_LENGTH: usize = Tag::MAX_CHAR_LENGTH;

    /// Creates a new `Moniker` from any type that implements `AsRef<str>` and
    /// `Into<CompactString>`.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the moniker is empty or more than 40 characters long.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::locale::Moniker;
    /// # use winget_types::locale::MonikerError;
    ///
    /// # fn main() -> Result<(), MonikerError>  {
    /// let moniker = Moniker::new("vscode")?;
    ///
    /// assert_eq!(moniker.as_str(), "vscode");
    /// # Ok(())
    /// # }
    /// ```
    pub fn new<T: AsRef<str> + Into<CompactString>>(moniker: T) -> Result<Self, MonikerError> {
        match Tag::new(moniker) {
            Ok(tag) => Ok(Self(tag)),
            Err(TagError::Empty) => Err(MonikerError::Empty),
            Err(TagError::TooLong(char_count)) => Err(MonikerError::TooLong(char_count)),
        }
    }

    /// Extracts a string slice containing the entire `Moniker`.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl AsRef<str> for Moniker {
    fn as_ref(&self) -> &str {
        self.0.as_ref()
    }
}

impl Deref for Moniker {
    type Target = Tag;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl fmt::Display for Moniker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Moniker {
    type Err = MonikerError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl TryFrom<CompactString> for Moniker {
    type Error = MonikerError;

    #[inline]
    fn try_from(value: CompactString) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use rstest::rstest;

    use super::Moniker;

    #[rstest]
    #[case::empty("", "moniker must not be empty")]
    #[case::too_long(
        &"a".repeat(41),
        "moniker must not have more than 40 characters but has 41"
    )]
    fn error_names_the_moniker(#[case] moniker: &str, #[case] expected: &str) {
        assert_eq!(
            moniker.parse::<Moniker>().unwrap_err().to_string(),
            expected
        );
    }

    #[test]
    fn max_length() {
        // Characters, not bytes, are counted
        let moniker = "🦀".repeat(40);

        assert_eq!(moniker.parse::<Moniker>().unwrap().as_str(), moniker);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_error_names_the_moniker() {
        let error = serde_yaml::from_str::<Moniker>(&"a".repeat(41)).unwrap_err();

        assert!(
            error
                .to_string()
                .contains("moniker must not have more than 40 characters but has 41"),
            "{error}"
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trip() {
        let moniker = serde_yaml::from_str::<Moniker>("vscode").unwrap();

        assert_eq!(moniker.as_str(), "vscode");
        assert_eq!(serde_yaml::to_string(&moniker).unwrap(), "vscode\n");
    }
}

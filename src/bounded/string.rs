use core::{borrow::Borrow, fmt, ops::Deref, str::FromStr};

use compact_str::CompactString;

use super::LengthError;

/// A string with from 1 to `MAX` characters, for a value that the manifest schema limits only by
/// its length.
///
/// It dereferences to a [`str`] for reading.
///
/// # Examples
///
/// ```
/// use winget_types::{BoundedString, LengthError};
///
/// let string = "NetFx3".parse::<BoundedString<6>>()?;
/// assert_eq!(string.as_str(), "NetFx3");
///
/// assert_eq!(BoundedString::<6>::new(""), Err(LengthError::Empty));
/// assert!(BoundedString::<5>::new("NetFx3").is_err());
/// # Ok::<(), LengthError>(())
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "CompactString"))]
#[repr(transparent)]
pub struct BoundedString<const MAX: usize>(CompactString);

impl<const MAX: usize> BoundedString<MAX> {
    /// The maximum number of characters in the string.
    pub const MAX_CHAR_LENGTH: usize = MAX;

    /// Creates a new `BoundedString` from any type that implements `AsRef<str>` and
    /// `Into<CompactString>`.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the string is empty or more than `MAX` characters long.
    pub fn new<T: AsRef<str> + Into<CompactString>>(string: T) -> Result<Self, LengthError> {
        LengthError::check(string.as_ref(), MAX)?;

        Ok(Self(string.into()))
    }

    /// Creates a new `BoundedString` from any type that implements `Into<CompactString>` without
    /// checking its length.
    ///
    /// # Safety
    ///
    /// The string must not be empty or more than `MAX` characters long.
    #[must_use]
    #[inline]
    pub unsafe fn new_unchecked<T: Into<CompactString>>(string: T) -> Self {
        Self(string.into())
    }

    /// Extracts a string slice containing the entire `BoundedString`.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Returns the [`CompactString`], consuming the `BoundedString`.
    #[must_use]
    #[inline]
    pub fn into_inner(self) -> CompactString {
        self.0
    }
}

// There's no `DerefMut`, as changing the string in place could break its limits
impl<const MAX: usize> Deref for BoundedString<MAX> {
    type Target = str;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl<const MAX: usize> AsRef<str> for BoundedString<MAX> {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// Lets a set of `BoundedString`s be searched with a `&str`.
impl<const MAX: usize> Borrow<str> for BoundedString<MAX> {
    #[inline]
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl<const MAX: usize> fmt::Display for BoundedString<MAX> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<const MAX: usize> FromStr for BoundedString<MAX> {
    type Err = LengthError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl<const MAX: usize> TryFrom<CompactString> for BoundedString<MAX> {
    type Error = LengthError;

    #[inline]
    fn try_from(value: CompactString) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::BoundedString;
    use crate::{BoundedSet, LengthError};

    #[test]
    fn empty() {
        assert_eq!(BoundedString::<3>::new(""), Err(LengthError::Empty));
    }

    #[test]
    fn counts_characters() {
        let string = "🦀".repeat(3);

        assert_eq!(BoundedString::<3>::new(&*string).unwrap().as_str(), string);
        assert_eq!(
            BoundedString::<2>::new(&*string),
            Err(LengthError::TooLong { max: 2, count: 3 })
        );
    }

    #[test]
    fn error_names_the_limit() {
        assert_eq!(
            BoundedString::<2>::new("abc").unwrap_err().to_string(),
            "value must not have more than 2 characters but has 3"
        );
    }

    #[test]
    fn set_contains_str() {
        let set = BoundedSet::<BoundedString<8>, 2>::from(["NetFx3".parse().unwrap()]);

        assert!(set.contains("NetFx3"));
        assert!(!set.contains("NetFx4"));
    }
}

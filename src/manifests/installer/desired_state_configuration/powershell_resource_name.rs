use core::{fmt, str::FromStr};

use compact_str::CompactString;
use thiserror::Error;

/// The name of a DSC resource in a PowerShell module, such as `ExampleResource`.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "CompactString"))]
#[repr(transparent)]
pub struct PowerShellResourceName(CompactString);

/// The error returned when a value isn't a valid [`PowerShellResourceName`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[non_exhaustive]
pub enum PowerShellResourceNameError {
    #[error("PowerShell resource name must not be empty")]
    Empty,
    #[error(
        "PowerShell resource name must not have more than {} characters but has {_0}",
        PowerShellResourceName::MAX_CHAR_LENGTH
    )]
    TooLong(usize),
    #[error(
        "PowerShell resource name must start with an ASCII letter and only have ASCII letters, digits, hyphens and underscores"
    )]
    InvalidFormat,
}

impl PowerShellResourceName {
    /// The maximum number of characters in a [`PowerShellResourceName`].
    pub const MAX_CHAR_LENGTH: usize = 100;

    /// Creates a new `PowerShellResourceName` from any type that implements `AsRef<str>` and
    /// `Into<CompactString>`.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the PowerShell resource name is empty, more than 100 characters long, or
    /// doesn't have the format that the manifest schema requires.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::PowerShellResourceName;
    /// # use winget_types::installer::PowerShellResourceNameError;
    ///
    /// # fn main() -> Result<(), PowerShellResourceNameError>  {
    /// let name = PowerShellResourceName::new("ExampleResource")?;
    ///
    /// assert_eq!(name.as_str(), "ExampleResource");
    /// # Ok(())
    /// # }
    /// ```
    pub fn new<T: AsRef<str> + Into<CompactString>>(
        value: T,
    ) -> Result<Self, PowerShellResourceNameError> {
        let value_str = value.as_ref();

        if value_str.is_empty() {
            return Err(PowerShellResourceNameError::Empty);
        }

        let char_count = value_str.chars().count();
        if char_count > Self::MAX_CHAR_LENGTH {
            return Err(PowerShellResourceNameError::TooLong(char_count));
        }

        if !is_valid_format(value_str) {
            return Err(PowerShellResourceNameError::InvalidFormat);
        }

        Ok(Self(value.into()))
    }

    /// Creates a new `PowerShellResourceName` from any type that implements
    /// `Into<CompactString>` without checking its validity.
    ///
    /// # Safety
    ///
    /// The value must be one that [`new`](Self::new) accepts.
    #[must_use]
    #[inline]
    pub unsafe fn new_unchecked<T: Into<CompactString>>(value: T) -> Self {
        Self(value.into())
    }

    /// Extracts a string slice containing the entire `PowerShellResourceName`.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// Matches `^[A-Za-z][-_A-Za-z0-9]*$`.
fn is_valid_format(name: &str) -> bool {
    name.starts_with(|char: char| char.is_ascii_alphabetic())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

impl AsRef<str> for PowerShellResourceName {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for PowerShellResourceName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for PowerShellResourceName {
    type Err = PowerShellResourceNameError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl TryFrom<CompactString> for PowerShellResourceName {
    type Error = PowerShellResourceNameError;

    #[inline]
    fn try_from(value: CompactString) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

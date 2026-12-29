use core::{fmt, str::FromStr};

use compact_str::CompactString;
use thiserror::Error;

/// The name of a PowerShell module, such as `Contoso.Module`.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "CompactString"))]
#[repr(transparent)]
pub struct PowerShellModuleName(CompactString);

/// The error returned when a value isn't a valid [`PowerShellModuleName`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[non_exhaustive]
pub enum PowerShellModuleNameError {
    #[error("PowerShell module name must not be empty")]
    Empty,
    #[error(
        "PowerShell module name must not have more than {} characters but has {_0}",
        PowerShellModuleName::MAX_CHAR_LENGTH
    )]
    TooLong(usize),
    #[error(
        "PowerShell module name must be ASCII letters, digits and underscores, separated by single dots or hyphens"
    )]
    InvalidFormat,
}

impl PowerShellModuleName {
    /// The maximum number of characters in a [`PowerShellModuleName`].
    pub const MAX_CHAR_LENGTH: usize = 100;

    /// Creates a new `PowerShellModuleName` from any type that implements `AsRef<str>` and
    /// `Into<CompactString>`.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the PowerShell module name is empty, more than 100 characters long, or
    /// doesn't have the format that the manifest schema requires.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::PowerShellModuleName;
    /// # use winget_types::installer::PowerShellModuleNameError;
    ///
    /// # fn main() -> Result<(), PowerShellModuleNameError>  {
    /// let name = PowerShellModuleName::new("Contoso.Module")?;
    ///
    /// assert_eq!(name.as_str(), "Contoso.Module");
    /// # Ok(())
    /// # }
    /// ```
    pub fn new<T: AsRef<str> + Into<CompactString>>(
        value: T,
    ) -> Result<Self, PowerShellModuleNameError> {
        let value_str = value.as_ref();

        if value_str.is_empty() {
            return Err(PowerShellModuleNameError::Empty);
        }

        let char_count = value_str.chars().count();
        if char_count > Self::MAX_CHAR_LENGTH {
            return Err(PowerShellModuleNameError::TooLong(char_count));
        }

        if !is_valid_format(value_str) {
            return Err(PowerShellModuleNameError::InvalidFormat);
        }

        Ok(Self(value.into()))
    }

    /// Creates a new `PowerShellModuleName` from any type that implements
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

    /// Extracts a string slice containing the entire `PowerShellModuleName`.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// Matches `^\w+([.-]\w+)*$`.
fn is_valid_format(name: &str) -> bool {
    name.split(['.', '-']).all(super::is_word)
}

impl AsRef<str> for PowerShellModuleName {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for PowerShellModuleName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for PowerShellModuleName {
    type Err = PowerShellModuleNameError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl TryFrom<CompactString> for PowerShellModuleName {
    type Error = PowerShellModuleNameError;

    #[inline]
    fn try_from(value: CompactString) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

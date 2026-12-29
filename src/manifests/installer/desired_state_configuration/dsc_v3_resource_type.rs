use core::{fmt, str::FromStr};

use compact_str::CompactString;
use thiserror::Error;

/// The type of a DSC v3 resource, named as `Publisher.Product.Component/ResourceName`.
///
/// The product and component portions of the name are optional.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "CompactString"))]
#[repr(transparent)]
pub struct DscV3ResourceType(CompactString);

/// The error returned when a value isn't a valid [`DscV3ResourceType`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[non_exhaustive]
pub enum DscV3ResourceTypeError {
    #[error("DSC v3 resource type must not be empty")]
    Empty,
    #[error(
        "DSC v3 resource type must not have more than {} characters but has {_0}",
        DscV3ResourceType::MAX_CHAR_LENGTH
    )]
    TooLong(usize),
    #[error(
        "DSC v3 resource type must be `Publisher.Product.Component/ResourceName` with only ASCII letters, digits and underscores in each part, where the product and component are optional"
    )]
    InvalidFormat,
}

impl DscV3ResourceType {
    /// The maximum number of characters in a [`DscV3ResourceType`].
    pub const MAX_CHAR_LENGTH: usize = 256;

    /// Creates a new `DscV3ResourceType` from any type that implements `AsRef<str>` and
    /// `Into<CompactString>`.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the DSC v3 resource type is empty, more than 256 characters long, or
    /// doesn't have the format that the manifest schema requires.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::DscV3ResourceType;
    /// # use winget_types::installer::DscV3ResourceTypeError;
    ///
    /// # fn main() -> Result<(), DscV3ResourceTypeError>  {
    /// let name = DscV3ResourceType::new("Contoso.App/Resource")?;
    ///
    /// assert_eq!(name.as_str(), "Contoso.App/Resource");
    /// # Ok(())
    /// # }
    /// ```
    pub fn new<T: AsRef<str> + Into<CompactString>>(
        value: T,
    ) -> Result<Self, DscV3ResourceTypeError> {
        let value_str = value.as_ref();

        if value_str.is_empty() {
            return Err(DscV3ResourceTypeError::Empty);
        }

        let char_count = value_str.chars().count();
        if char_count > Self::MAX_CHAR_LENGTH {
            return Err(DscV3ResourceTypeError::TooLong(char_count));
        }

        if !is_valid_format(value_str) {
            return Err(DscV3ResourceTypeError::InvalidFormat);
        }

        Ok(Self(value.into()))
    }

    /// Creates a new `DscV3ResourceType` from any type that implements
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

    /// Extracts a string slice containing the entire `DscV3ResourceType`.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// Matches `^\w+(\.\w+){0,2}\/\w+$`.
fn is_valid_format(resource_type: &str) -> bool {
    resource_type
        .split_once('/')
        .is_some_and(|(owner, resource)| {
            owner.split('.').count() <= 3
                && owner.split('.').all(super::is_word)
                && super::is_word(resource)
        })
}

impl AsRef<str> for DscV3ResourceType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for DscV3ResourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for DscV3ResourceType {
    type Err = DscV3ResourceTypeError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl TryFrom<CompactString> for DscV3ResourceType {
    type Error = DscV3ResourceTypeError;

    #[inline]
    fn try_from(value: CompactString) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

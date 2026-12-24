use core::{fmt, ops::Deref, str::FromStr};

use super::LengthError;
use crate::{Path, PathBuf};

/// A Windows path with from 1 to `MAX` characters, for a path that the manifest schema limits.
///
/// It dereferences to a [`Path`] for reading.
///
/// # Examples
///
/// ```
/// use winget_types::{BoundedPath, LengthError};
///
/// let path = r"bin\app.exe".parse::<BoundedPath<512>>()?;
/// assert_eq!(path.file_name(), Some("app.exe"));
///
/// assert_eq!(BoundedPath::<512>::new(""), Err(LengthError::Empty));
/// # Ok::<(), LengthError>(())
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "PathBuf"))]
#[repr(transparent)]
pub struct BoundedPath<const MAX: usize>(PathBuf);

impl<const MAX: usize> BoundedPath<MAX> {
    /// The maximum number of characters in the path.
    pub const MAX_CHAR_LENGTH: usize = MAX;

    /// Creates a new `BoundedPath` from any type that implements `Into<PathBuf>`.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the path is empty or more than `MAX` characters long.
    pub fn new<T: Into<PathBuf>>(path: T) -> Result<Self, LengthError> {
        let path = path.into();
        LengthError::check(path.as_str(), MAX)?;

        Ok(Self(path))
    }

    /// Creates a new `BoundedPath` from any type that implements `Into<PathBuf>` without checking
    /// its length.
    ///
    /// # Safety
    ///
    /// The path must not be empty or more than `MAX` characters long.
    #[must_use]
    #[inline]
    pub unsafe fn new_unchecked<T: Into<PathBuf>>(path: T) -> Self {
        Self(path.into())
    }

    /// Returns the path as a [`Path`].
    #[must_use]
    #[inline]
    pub fn as_path(&self) -> &Path {
        self.0.as_path()
    }

    /// Extracts a string slice containing the entire path.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Returns the [`PathBuf`], consuming the `BoundedPath`.
    #[must_use]
    #[inline]
    pub fn into_inner(self) -> PathBuf {
        self.0
    }
}

// There's no `DerefMut`, as changing the path in place could break its limits
impl<const MAX: usize> Deref for BoundedPath<MAX> {
    type Target = Path;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.as_path()
    }
}

impl<const MAX: usize> AsRef<Path> for BoundedPath<MAX> {
    #[inline]
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

impl<const MAX: usize> AsRef<str> for BoundedPath<MAX> {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl<const MAX: usize> fmt::Display for BoundedPath<MAX> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<const MAX: usize> FromStr for BoundedPath<MAX> {
    type Err = LengthError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl<const MAX: usize> TryFrom<PathBuf> for BoundedPath<MAX> {
    type Error = LengthError;

    #[inline]
    fn try_from(value: PathBuf) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::BoundedPath;
    use crate::LengthError;

    #[test]
    fn empty() {
        assert_eq!(BoundedPath::<3>::new(""), Err(LengthError::Empty));
    }

    #[test]
    fn counts_characters() {
        assert_eq!(BoundedPath::<3>::new(r"é\é").unwrap().as_str(), r"é\é");
        assert_eq!(
            BoundedPath::<2>::new(r"é\é"),
            Err(LengthError::TooLong { max: 2, count: 3 })
        );
    }
}

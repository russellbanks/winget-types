use core::{fmt, str::FromStr};

use thiserror::Error;

use super::{DISALLOWED_CHARACTERS, utils::is_reserved_name, version::Version};

/// The version of a package, such as `1.2.3`.
///
/// Unlike a [`ManifestVersion`], it can have any number of parts, and they don't need to be
/// numbers. Package versions compare the way WinGet compares them, so `1.10` is greater than
/// `1.9`.
///
/// [`ManifestVersion`]: crate::ManifestVersion
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "Version"))]
#[repr(transparent)]
pub struct PackageVersion(Version);

/// The error returned when a value isn't a valid [`PackageVersion`].
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PackageVersionError {
    #[error("package version contains invalid character {_0:?}")]
    InvalidCharacter(char),
    #[error("package version must not be empty")]
    Empty,
    #[error("package version must not be a reserved name such as `..` or `CON`")]
    Reserved,
    #[error(
        "package version must not have more than {} characters",
        PackageVersion::MAX_CHAR_LENGTH
    )]
    TooLong,
}

impl PackageVersion {
    const MAX_CHAR_LENGTH: usize = 128;

    /// Creates a new `PackageVersion` from any type that implements `AsRef<str>`, trimming the
    /// whitespace around it.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the trimmed version is empty, more than 128 characters long, contains a
    /// disallowed character (control or one of [`DISALLOWED_CHARACTERS`]), or is a name that
    /// Windows reserves, such as `..` or `CON`.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::PackageVersion;
    /// # use winget_types::PackageVersionError;
    ///
    /// # fn main() -> Result<(), PackageVersionError>  {
    /// let version = PackageVersion::new("1.2.3")?;
    /// let other_version = PackageVersion::new("1.2.4.0")?;
    ///
    /// assert!(version < other_version);
    /// # Ok(())
    /// # }
    /// ```
    pub fn new<T: AsRef<str>>(version: T) -> Result<Self, PackageVersionError> {
        // `Version` trims whitespace, so only what's left of the version is checked
        let version = version.as_ref().trim();

        if version.is_empty() {
            return Err(PackageVersionError::Empty);
        }

        // WinGet uses the version in the names of files and folders, where `..` is the parent folder
        // https://github.com/microsoft/winget-cli/blob/v1.30.320/src/AppInstallerCommonCore/Manifest/ManifestValidation.cpp#L166-L183
        if is_reserved_name(version) {
            return Err(PackageVersionError::Reserved);
        }

        let char_count = version.chars().try_fold(0, |char_count, char| {
            if DISALLOWED_CHARACTERS.contains(&char) || char.is_control() {
                return Err(PackageVersionError::InvalidCharacter(char));
            }

            Ok(char_count + 1)
        })?;

        if char_count > Self::MAX_CHAR_LENGTH {
            return Err(PackageVersionError::TooLong);
        }

        Ok(Self(Version::new(version)))
    }

    /// Creates a new `PackageVersion` from any type that implements `AsRef<str>`, without checking
    /// its validity.
    ///
    /// # Safety
    ///
    /// The trimmed version must not be empty, be more than 128 characters long, contain a
    /// disallowed character (control, or one of [`DISALLOWED_CHARACTERS`]), or be a name that Windows
    /// reserves, such as `..` or `CON`.
    #[inline]
    pub unsafe fn new_unchecked<T: AsRef<str>>(version: T) -> Self {
        Self(Version::new(version))
    }

    /// Returns true if the version matches `latest` (case-insensitive).
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::PackageVersion;
    /// # use winget_types::PackageVersionError;
    ///
    /// # fn main() -> Result<(), PackageVersionError> {
    /// assert!(PackageVersion::new("latest")?.is_latest());
    /// assert!(PackageVersion::new("LATEST")?.is_latest());
    /// assert!(!PackageVersion::new("1.2.3")?.is_latest());
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    #[inline]
    pub fn is_latest(&self) -> bool {
        self.0.is_latest()
    }

    /// Extracts a string slice containing the entire `PackageVersion`.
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

    /// Finds the closest version to this version from a given list of package versions.
    ///
    /// See [`Version::closest`] for how the closest version is chosen.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::PackageVersion;
    /// # use winget_types::PackageVersionError;
    ///
    /// # fn main() -> Result<(), PackageVersionError> {
    /// let versions = [PackageVersion::new("1.2.5")?, PackageVersion::new("1.2.0")?];
    ///
    /// let version = PackageVersion::new("1.2.3")?;
    ///
    /// assert_eq!(version.closest(&versions).map(PackageVersion::as_str), Some("1.2.5"));
    /// # Ok(())
    /// # }
    /// ```
    #[inline]
    pub fn closest<'iter, I>(&self, versions: I) -> Option<&'iter Self>
    where
        I: IntoIterator<Item = &'iter Self>,
    {
        self.0.closest(versions)
    }
}

impl fmt::Display for PackageVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for PackageVersion {
    type Err = PackageVersionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl<'ver> From<&'ver PackageVersion> for &'ver Version {
    #[inline]
    fn from(value: &'ver PackageVersion) -> Self {
        &value.0
    }
}

impl TryFrom<Version> for PackageVersion {
    type Error = PackageVersionError;

    #[inline]
    fn try_from(value: Version) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl PartialEq<Version> for PackageVersion {
    fn eq(&self, other: &Version) -> bool {
        self.0.eq(other)
    }
}

impl PartialEq<PackageVersion> for Version {
    fn eq(&self, other: &PackageVersion) -> bool {
        self.eq(&other.0)
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;

    use rstest::rstest;

    use super::{DISALLOWED_CHARACTERS, PackageVersion, PackageVersionError};

    #[test]
    fn empty_package_version() {
        assert_eq!(PackageVersion::new(""), Err(PackageVersionError::Empty));
    }

    #[rstest]
    fn blank_package_version(#[values(" ", "   ", "\u{3000}")] version: &str) {
        assert_eq!(
            PackageVersion::new(version),
            Err(PackageVersionError::Empty)
        );
    }

    #[rstest]
    fn trims_whitespace(
        #[values(" 1.2.3 ", "\t1.2.3", "1.2.3\r\n", "\u{3000}1.2.3")] version: &str,
    ) {
        assert_eq!(PackageVersion::new(version).unwrap().as_str(), "1.2.3");
    }

    #[test]
    fn counts_characters_once_trimmed() {
        let version = "1".repeat(PackageVersion::MAX_CHAR_LENGTH);

        assert_eq!(
            PackageVersion::new(format!(" {version} "))
                .unwrap()
                .as_str(),
            version
        );
    }

    /// Only the whitespace around a version is trimmed.
    #[test]
    fn control_character_inside_package_version() {
        assert_eq!(
            PackageVersion::new("1.2\t3"),
            Err(PackageVersionError::InvalidCharacter('\t'))
        );
    }

    #[rstest]
    fn reserved_package_version(#[values("..", " .. ", "..1", "CON", "nul.1")] version: &str) {
        assert_eq!(
            PackageVersion::new(version),
            Err(PackageVersionError::Reserved)
        );
    }

    #[rstest]
    fn dots_in_package_version(#[values(".1.21.0", "1..2", "1..")] version: &str) {
        assert_eq!(PackageVersion::new(version).unwrap().as_str(), version);
    }

    #[test]
    fn disallowed_characters_in_package_version() {
        for char in DISALLOWED_CHARACTERS {
            assert_eq!(
                format!("1.2{char}3").parse::<PackageVersion>(),
                Err(PackageVersionError::InvalidCharacter(char))
            );
        }
    }

    #[test]
    fn control_characters_in_package_version() {
        assert_eq!(
            "1.2\x003".parse::<PackageVersion>(),
            Err(PackageVersionError::InvalidCharacter('\0'))
        );
    }

    #[test]
    fn unicode_package_version_max_length() {
        let version = "🦀".repeat(PackageVersion::MAX_CHAR_LENGTH);

        // Ensure that it's character length that's being checked and not byte or UTF-16 length
        assert!(version.len() > PackageVersion::MAX_CHAR_LENGTH);
        assert!(version.encode_utf16().count() > PackageVersion::MAX_CHAR_LENGTH);
        assert_eq!(version.chars().count(), PackageVersion::MAX_CHAR_LENGTH);
        assert!(PackageVersion::new(version).is_ok());
    }

    #[test]
    fn package_version_too_long() {
        let version = "🦀".repeat(PackageVersion::MAX_CHAR_LENGTH + 1);

        assert_eq!(
            version.parse::<PackageVersion>(),
            Err(PackageVersionError::TooLong)
        );
    }
}

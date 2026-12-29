use core::{fmt, num::ParseIntError, str::FromStr};

use thiserror::Error;

use crate::utils::{parse_version_part, part_error_reason};

/// The version of the manifest schema that a manifest follows, such as `1.28.0`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct ManifestVersion(u16, u16, u16);

/// The error returned when a value isn't a valid [`ManifestVersion`].
#[derive(Error, Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ManifestVersionError {
    #[error("manifest version must have a minor part")]
    NoMinorVersion,
    #[error("manifest version must have a patch part")]
    NoPatchVersion,
    #[error("manifest version parts must not have a sign")]
    Sign,
    #[error("manifest version parts must not have leading zeros")]
    LeadingZero,
    #[error("manifest version part {}", part_error_reason(.0))]
    InvalidPart(#[from] ParseIntError),
}

impl ManifestVersion {
    /// The latest manifest version, which this crate's types follow.
    pub const DEFAULT: Self = Self(1, 28, 0);
    const PARTS_COUNT: u8 = 3;
    const SEPARATOR: char = '.';

    /// Creates a new `ManifestVersion` from a `major`, `minor`, and `patch` part.
    #[must_use]
    #[inline]
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self(major, minor, patch)
    }

    /// Returns the major version.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::ManifestVersion;
    /// let minimum_os_version = ManifestVersion::new(1, 9, 0);
    /// assert_eq!(minimum_os_version.major(), 1);
    /// ```
    #[must_use]
    #[inline]
    pub const fn major(self) -> u16 {
        self.0
    }

    /// Returns the minor version.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::ManifestVersion;
    /// let minimum_os_version = ManifestVersion::new(1, 9, 0);
    /// assert_eq!(minimum_os_version.minor(), 9);
    /// ```
    #[must_use]
    #[inline]
    pub const fn minor(self) -> u16 {
        self.1
    }

    /// Returns the patch version.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::ManifestVersion;
    /// let minimum_os_version = ManifestVersion::new(1, 9, 0);
    /// assert_eq!(minimum_os_version.patch(), 0);
    /// ```
    #[must_use]
    #[inline]
    pub const fn patch(self) -> u16 {
        self.2
    }

    /// Updates the manifest version to the [latest](Self::DEFAULT) version.
    #[inline]
    pub const fn update(&mut self) {
        *self = Self::DEFAULT;
    }
}

impl Default for ManifestVersion {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl fmt::Display for ManifestVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

impl FromStr for ManifestVersion {
    type Err = ManifestVersionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_part(part: &str) -> Result<u16, ManifestVersionError> {
            parse_version_part(
                part,
                ManifestVersionError::Sign,
                ManifestVersionError::LeadingZero,
            )
        }

        let mut parts = s.splitn(Self::PARTS_COUNT as usize, Self::SEPARATOR);

        // There's always a first part, which is empty if the string is
        let major = parse_part(parts.next().unwrap_or_default())?;
        let minor = parse_part(parts.next().ok_or(ManifestVersionError::NoMinorVersion)?)?;
        let patch = parse_part(parts.next().ok_or(ManifestVersionError::NoPatchVersion)?)?;

        Ok(Self::new(major, minor, patch))
    }
}

impl From<(u16, u16, u16)> for ManifestVersion {
    fn from((major, minor, patch): (u16, u16, u16)) -> Self {
        Self::new(major, minor, patch)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ManifestVersion {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        crate::utils::deserialize_from_str(deserializer)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ManifestVersion
where
    Self: fmt::Display,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(&self)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{ManifestVersion, ManifestVersionError};

    #[rstest]
    #[case("1.28.0", ManifestVersion(1, 28, 0))]
    #[case("0.0.0", ManifestVersion(0, 0, 0))]
    #[case("65535.65535.65535", ManifestVersion(u16::MAX, u16::MAX, u16::MAX))]
    fn valid_manifest_version(#[case] manifest_version: &str, #[case] expected: ManifestVersion) {
        assert_eq!(manifest_version.parse::<ManifestVersion>(), Ok(expected));
    }

    #[rstest]
    #[case("01.28.0", ManifestVersionError::LeadingZero)]
    #[case("1.028.0", ManifestVersionError::LeadingZero)]
    #[case("1.28.00", ManifestVersionError::LeadingZero)]
    #[case("+1.28.0", ManifestVersionError::Sign)]
    #[case("1.+28.0", ManifestVersionError::Sign)]
    #[case("1.28.+0", ManifestVersionError::Sign)]
    fn non_canonical_manifest_version_part(
        #[case] manifest_version: &str,
        #[case] expected: ManifestVersionError,
    ) {
        assert_eq!(manifest_version.parse::<ManifestVersion>(), Err(expected));
    }

    #[rstest]
    #[case("1", ManifestVersionError::NoMinorVersion)]
    #[case("1.28", ManifestVersionError::NoPatchVersion)]
    fn missing_manifest_version_part(
        #[case] manifest_version: &str,
        #[case] expected: ManifestVersionError,
    ) {
        assert_eq!(manifest_version.parse::<ManifestVersion>(), Err(expected));
    }

    #[rstest]
    #[case("1.65536.0", "manifest version part must not be greater than 65535")]
    #[case("1.x.0", "manifest version part must only have digits")]
    #[case("1.-1.0", "manifest version part must only have digits")]
    #[case("1..0", "manifest version part must not be empty")]
    #[case("", "manifest version part must not be empty")]
    fn invalid_part_message(#[case] manifest_version: &str, #[case] expected: &str) {
        use alloc::string::ToString;

        let error = manifest_version.parse::<ManifestVersion>().unwrap_err();

        assert!(matches!(error, ManifestVersionError::InvalidPart(_)));
        assert_eq!(error.to_string(), expected);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_keeps_invalid_part_reason() {
        use alloc::string::ToString;

        let error = serde_yaml::from_str::<ManifestVersion>("1.65536.0").unwrap_err();

        assert!(
            error
                .to_string()
                .contains("manifest version part must not be greater than 65535"),
            "{error}"
        );
    }
}

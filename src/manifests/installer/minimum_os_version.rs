use core::{fmt, num::ParseIntError, str::FromStr};

use thiserror::Error;

use crate::utils::{parse_version_part, part_error_reason};

/// The minimum version of Windows that an installer supports, such as `10.0.17763.0`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct MinimumOsVersion(u16, u16, u16, u16);

/// The error returned when a value isn't a valid [`MinimumOsVersion`].
#[derive(Error, Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum MinimumOsVersionError {
    #[error("minimum OS version parts must not have a sign")]
    Sign,
    #[error("minimum OS version parts must not have leading zeros")]
    LeadingZero,
    #[error("minimum OS version part {}", part_error_reason(.0))]
    InvalidPart(#[from] ParseIntError),
}

impl MinimumOsVersion {
    const MAX_PARTS: usize = 4;
    const SEPARATOR: char = '.';

    /// Creates a new `MinimumOsVersion` from a `major`, `minor`, `build`, and `revision`
    /// part.
    #[must_use]
    #[inline]
    pub const fn new(major: u16, minor: u16, build: u16, revision: u16) -> Self {
        Self(major, minor, build, revision)
    }

    /// Returns the major version.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::MinimumOsVersion;
    /// let minimum_os_version = MinimumOsVersion::new(10, 0, 17763, 0);
    /// assert_eq!(minimum_os_version.major(), 10);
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
    /// # use winget_types::installer::MinimumOsVersion;
    /// let minimum_os_version = MinimumOsVersion::new(1, 2, 3, 4);
    /// assert_eq!(minimum_os_version.minor(), 2);
    /// ```
    #[must_use]
    #[inline]
    pub const fn minor(self) -> u16 {
        self.1
    }

    /// Returns the build number, such as `17763` for Windows 10, version 1809.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::MinimumOsVersion;
    /// let minimum_os_version = MinimumOsVersion::new(10, 0, 17763, 0);
    /// assert_eq!(minimum_os_version.build(), 17763);
    /// ```
    #[must_use]
    #[inline]
    pub const fn build(self) -> u16 {
        self.2
    }

    /// Returns the revision number.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::MinimumOsVersion;
    /// let minimum_os_version = MinimumOsVersion::new(1, 2, 3, 4);
    /// assert_eq!(minimum_os_version.revision(), 4);
    /// ```
    #[must_use]
    #[inline]
    pub const fn revision(self) -> u16 {
        self.3
    }
}

impl fmt::Display for MinimumOsVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}.{}", self.0, self.1, self.2, self.3)
    }
}

impl FromStr for MinimumOsVersion {
    type Err = MinimumOsVersionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_part(part: &str) -> Result<u16, MinimumOsVersionError> {
            parse_version_part(
                part,
                MinimumOsVersionError::Sign,
                MinimumOsVersionError::LeadingZero,
            )
        }

        let mut parts = s.splitn(Self::MAX_PARTS, Self::SEPARATOR);

        // There's always a first part, which is empty if the string is
        let major = parse_part(parts.next().unwrap_or_default())?;
        let minor = parts.next().map_or(Ok(0), parse_part)?;
        let build = parts.next().map_or(Ok(0), parse_part)?;
        let revision = parts.next().map_or(Ok(0), parse_part)?;

        Ok(Self(major, minor, build, revision))
    }
}

impl From<(u16, u16, u16, u16)> for MinimumOsVersion {
    #[inline]
    fn from((major, minor, build, revision): (u16, u16, u16, u16)) -> Self {
        Self::new(major, minor, build, revision)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for MinimumOsVersion {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        crate::utils::deserialize_from_str(deserializer)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for MinimumOsVersion {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(&self)
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use rstest::rstest;

    use super::{MinimumOsVersion, MinimumOsVersionError};

    #[rstest]
    #[case("10.0.17763.0", MinimumOsVersion(10, 0, 17763, 0))]
    #[case("11", MinimumOsVersion(11, 0, 0, 0))]
    #[case("10.1", MinimumOsVersion(10, 1, 0, 0))]
    #[case("0", MinimumOsVersion(0, 0, 0, 0))]
    #[case(
        "65535.65535.65535.65535",
        MinimumOsVersion(u16::MAX, u16::MAX, u16::MAX, u16::MAX)
    )]
    fn valid_minimum_os_version(
        #[case] minimum_os_version: &str,
        #[case] expected: MinimumOsVersion,
    ) {
        assert_eq!(
            minimum_os_version.parse::<MinimumOsVersion>().unwrap(),
            expected
        );
    }

    #[rstest]
    #[case("010.0", MinimumOsVersionError::LeadingZero)]
    #[case("10.00", MinimumOsVersionError::LeadingZero)]
    #[case("10.0.017763.0", MinimumOsVersionError::LeadingZero)]
    #[case("10.0.17763.00", MinimumOsVersionError::LeadingZero)]
    #[case("+10.0", MinimumOsVersionError::Sign)]
    #[case("10.+0", MinimumOsVersionError::Sign)]
    #[case("10.0.0.+0", MinimumOsVersionError::Sign)]
    fn non_canonical_minimum_os_version_part(
        #[case] minimum_os_version: &str,
        #[case] expected: MinimumOsVersionError,
    ) {
        assert_eq!(
            minimum_os_version.parse::<MinimumOsVersion>(),
            Err(expected)
        );
    }

    #[rstest]
    #[case(
        "10.0.65536.0",
        "minimum OS version part must not be greater than 65535"
    )]
    #[case("10.0.x.0", "minimum OS version part must only have digits")]
    #[case("10.-1", "minimum OS version part must only have digits")]
    #[case("10..0", "minimum OS version part must not be empty")]
    #[case("", "minimum OS version part must not be empty")]
    fn invalid_part_message(#[case] minimum_os_version: &str, #[case] expected: &str) {
        let error = minimum_os_version.parse::<MinimumOsVersion>().unwrap_err();

        assert!(matches!(error, MinimumOsVersionError::InvalidPart(_)));
        assert_eq!(error.to_string(), expected);
    }

    #[test]
    fn parts_are_named_as_windows_names_them() {
        let version = "10.0.17763.1".parse::<MinimumOsVersion>().unwrap();

        assert_eq!(version.major(), 10);
        assert_eq!(version.minor(), 0);
        assert_eq!(version.build(), 17763);
        assert_eq!(version.revision(), 1);
    }

    #[test]
    fn minimum_os_version_display() {
        let version = "1.2.3.4";

        assert_eq!(MinimumOsVersion(1, 2, 3, 4).to_string(), version);

        // Test round tripping
        assert_eq!(
            version.parse::<MinimumOsVersion>().unwrap().to_string(),
            version
        );
    }
}

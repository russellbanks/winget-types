use core::{fmt, num::ParseIntError, str::FromStr};

use thiserror::Error;

use crate::utils::{parse_version_part, part_error_reason};

/// The minimum version of Windows that an installer supports, such as `10.0.17763.0`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct MinimumOSVersion(u16, u16, u16, u16);

/// The error returned when a value isn't a valid [`MinimumOSVersion`].
#[derive(Error, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum MinimumOSVersionError {
    #[error("minimum OS version must have a major part")]
    NoVersionParts,
    #[error("minimum OS version parts must not have a sign")]
    Sign,
    #[error("minimum OS version parts must not have leading zeros")]
    LeadingZero,
    #[error("minimum OS version part {}", part_error_reason(.0))]
    InvalidPart(#[from] ParseIntError),
}

impl MinimumOSVersion {
    const MAX_PARTS: usize = 4;
    const SEPARATOR: char = '.';

    /// Creates a new `MinimumOSVersion` from a `major`, `minor`, `patch`, and `build` part.
    #[must_use]
    #[inline]
    pub const fn new(major: u16, minor: u16, patch: u16, build: u16) -> Self {
        Self(major, minor, patch, build)
    }

    /// Returns the major version.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::MinimumOSVersion;
    /// let minimum_os_version = MinimumOSVersion::new(10, 0, 17763, 0);
    /// assert_eq!(minimum_os_version.major(), 10);
    /// ```
    #[must_use]
    #[inline]
    pub const fn major(&self) -> u16 {
        self.0
    }

    /// Returns the minor version.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::MinimumOSVersion;
    /// let minimum_os_version = MinimumOSVersion::new(1, 2, 3, 4);
    /// assert_eq!(minimum_os_version.minor(), 2);
    /// ```
    #[must_use]
    #[inline]
    pub const fn minor(&self) -> u16 {
        self.1
    }

    /// Returns the patch version.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::MinimumOSVersion;
    /// let minimum_os_version = MinimumOSVersion::new(1, 2, 3, 4);
    /// assert_eq!(minimum_os_version.patch(), 3);
    /// ```
    #[must_use]
    #[inline]
    pub const fn patch(&self) -> u16 {
        self.2
    }

    /// Returns the build version.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::MinimumOSVersion;
    /// let minimum_os_version = MinimumOSVersion::new(1, 2, 3, 4);
    /// assert_eq!(minimum_os_version.build(), 4);
    /// ```
    #[must_use]
    #[inline]
    pub const fn build(&self) -> u16 {
        self.3
    }
}

impl fmt::Display for MinimumOSVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}.{}", self.0, self.1, self.2, self.3)
    }
}

impl FromStr for MinimumOSVersion {
    type Err = MinimumOSVersionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_part(part: &str) -> Result<u16, MinimumOSVersionError> {
            parse_version_part(
                part,
                MinimumOSVersionError::Sign,
                MinimumOSVersionError::LeadingZero,
            )
        }

        let mut parts = s.splitn(Self::MAX_PARTS, Self::SEPARATOR);

        let major = parse_part(parts.next().ok_or(MinimumOSVersionError::NoVersionParts)?)?;
        let minor = parts.next().map_or(Ok(0), parse_part)?;
        let patch = parts.next().map_or(Ok(0), parse_part)?;
        let build = parts.next().map_or(Ok(0), parse_part)?;

        Ok(Self(major, minor, patch, build))
    }
}

impl From<(u16, u16, u16, u16)> for MinimumOSVersion {
    #[inline]
    fn from((major, minor, patch, build): (u16, u16, u16, u16)) -> Self {
        Self::new(major, minor, patch, build)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for MinimumOSVersion {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        crate::utils::deserialize_from_str(deserializer)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for MinimumOSVersion {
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

    use super::{MinimumOSVersion, MinimumOSVersionError};

    #[rstest]
    #[case("10.0.17763.0", MinimumOSVersion(10, 0, 17763, 0))]
    #[case("11", MinimumOSVersion(11, 0, 0, 0))]
    #[case("10.1", MinimumOSVersion(10, 1, 0, 0))]
    #[case("0", MinimumOSVersion(0, 0, 0, 0))]
    #[case(
        "65535.65535.65535.65535",
        MinimumOSVersion(u16::MAX, u16::MAX, u16::MAX, u16::MAX)
    )]
    fn valid_minimum_os_version(
        #[case] minimum_os_version: &str,
        #[case] expected: MinimumOSVersion,
    ) {
        assert_eq!(
            minimum_os_version.parse::<MinimumOSVersion>().unwrap(),
            expected
        )
    }

    #[rstest]
    #[case("010.0", MinimumOSVersionError::LeadingZero)]
    #[case("10.00", MinimumOSVersionError::LeadingZero)]
    #[case("10.0.017763.0", MinimumOSVersionError::LeadingZero)]
    #[case("10.0.17763.00", MinimumOSVersionError::LeadingZero)]
    #[case("+10.0", MinimumOSVersionError::Sign)]
    #[case("10.+0", MinimumOSVersionError::Sign)]
    #[case("10.0.0.+0", MinimumOSVersionError::Sign)]
    fn non_canonical_minimum_os_version_part(
        #[case] minimum_os_version: &str,
        #[case] expected: MinimumOSVersionError,
    ) {
        assert_eq!(
            minimum_os_version.parse::<MinimumOSVersion>(),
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
    fn invalid_part_message(#[case] minimum_os_version: &str, #[case] expected: &str) {
        let error = minimum_os_version.parse::<MinimumOSVersion>().unwrap_err();

        assert!(matches!(error, MinimumOSVersionError::InvalidPart(_)));
        assert_eq!(error.to_string(), expected);
    }

    #[test]
    fn minimum_os_version_display() {
        let version = "1.2.3.4";

        assert_eq!(MinimumOSVersion(1, 2, 3, 4).to_string(), version);

        // Test round tripping
        assert_eq!(
            version.parse::<MinimumOSVersion>().unwrap().to_string(),
            version
        );
    }
}

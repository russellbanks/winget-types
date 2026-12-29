use core::{fmt, str::FromStr};

use enumset::EnumSetType;
use thiserror::Error;

/// An operating system that an installer supports.
///
/// A list of platforms is an [`EnumSet`](enumset::EnumSet), which serializes as a list of names in
/// the order of this enum. The WinGet schema doesn't allow a value to be listed more than once.
/// When deserializing, a repeated value is kept once rather than rejected, as with most of this
/// crate's other lists, so manifests that WinGet's validator would reject can still be read.
#[derive(Debug, EnumSetType, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
// See `Capability` for why this is only set with the `serde` feature
#[cfg_attr(feature = "serde", enumset(serialize_repr = "list"))]
#[non_exhaustive]
pub enum Platform {
    #[cfg_attr(feature = "serde", serde(rename = "Windows.Desktop"))]
    WindowsDesktop,
    #[cfg_attr(feature = "serde", serde(rename = "Windows.Universal"))]
    WindowsUniversal,
}

const WINDOWS_DESKTOP: &str = "Windows.Desktop";
const WINDOWS_UNIVERSAL: &str = "Windows.Universal";

impl Platform {
    /// Returns the platform's name in a manifest, such as `Windows.Desktop`.
    #[must_use]
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WindowsDesktop => WINDOWS_DESKTOP,
            Self::WindowsUniversal => WINDOWS_UNIVERSAL,
        }
    }
}

impl AsRef<str> for Platform {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Platform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The error returned when a value isn't a valid [`Platform`].
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[error("platform must be `{WINDOWS_DESKTOP}` or `{WINDOWS_UNIVERSAL}`")]
#[non_exhaustive]
pub struct ParsePlatformError;

impl FromStr for Platform {
    type Err = ParsePlatformError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            WINDOWS_DESKTOP => Ok(Self::WindowsDesktop),
            WINDOWS_UNIVERSAL => Ok(Self::WindowsUniversal),
            _ => Err(ParsePlatformError),
        }
    }
}

#[cfg(test)]
mod tests {
    use enumset::EnumSet;
    #[cfg(feature = "serde")]
    use indoc::indoc;
    #[cfg(feature = "serde")]
    use rstest::rstest;

    use super::{ParsePlatformError, Platform};

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(
        EnumSet::all(),
        indoc! {"
            - Windows.Desktop
            - Windows.Universal
        "}
    )]
    #[case(
        EnumSet::empty(),
        indoc! {"
            []
        "}
    )]
    #[case(
        EnumSet::only(Platform::WindowsDesktop),
        indoc! {"
            - Windows.Desktop
        "}
    )]
    #[case(
        EnumSet::only(Platform::WindowsUniversal),
        indoc! {"
            - Windows.Universal
        "}
    )]
    fn serialize_platform(#[case] platform: EnumSet<Platform>, #[case] expected: &str) {
        assert_eq!(serde_yaml::to_string(&platform).unwrap(), expected);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(
        indoc! {"
            - Windows.Desktop
            - Windows.Universal
        "},
        EnumSet::all(),
    )]
    #[case(
        indoc! {"
            []
        "},
        EnumSet::empty()
    )]
    #[case(
        indoc! {"
            - Windows.Desktop
        "},
        EnumSet::only(Platform::WindowsDesktop)
    )]
    #[case(
        indoc! {"
            - Windows.Universal
        "},
        EnumSet::only(Platform::WindowsUniversal)
    )]
    fn deserialize_platform(#[case] input: &str, #[case] expected: EnumSet<Platform>) {
        assert_eq!(
            serde_yaml::from_str::<EnumSet<Platform>>(input).unwrap(),
            expected
        );
    }

    /// The schema doesn't allow repeated values, but they're merged rather than rejected.
    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_merges_repeated_platforms() {
        let input = indoc! {"
            - Windows.Desktop
            - Windows.Universal
            - Windows.Desktop
        "};

        assert_eq!(
            serde_yaml::from_str::<EnumSet<Platform>>(input).unwrap(),
            EnumSet::all()
        );
    }

    /// `from_reader` can't lend out strings borrowed from its input.
    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_platform_from_reader() {
        let input = indoc! {"
            - Windows.Universal
        "};

        assert_eq!(
            serde_yaml::from_reader::<_, EnumSet<Platform>>(input.as_bytes()).unwrap(),
            EnumSet::only(Platform::WindowsUniversal)
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_unknown_platform() {
        use alloc::string::ToString;

        let error = serde_yaml::from_str::<EnumSet<Platform>>("- Windows.Xbox").unwrap_err();

        assert!(
            error.to_string().contains(
                "unknown variant `Windows.Xbox`, expected `Windows.Desktop` or `Windows.Universal`"
            ),
            "{error}"
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn platform_serialize_ordered() {
        let input = indoc! {"
            - Windows.Universal
            - Windows.Desktop
        "};

        let deserialized = serde_yaml::from_str::<EnumSet<Platform>>(input).unwrap();

        assert_eq!(
            serde_yaml::to_string(&deserialized).unwrap(),
            indoc! {"
                - Windows.Desktop
                - Windows.Universal
            "}
        );
    }

    #[test]
    fn from_str() {
        assert_eq!(
            "Windows.Desktop".parse::<Platform>(),
            Ok(Platform::WindowsDesktop)
        );
        assert_eq!(
            "Windows.Universal".parse::<Platform>(),
            Ok(Platform::WindowsUniversal)
        );
        assert_eq!(
            "WindowsDesktop".parse::<Platform>(),
            Err(ParsePlatformError)
        );
    }

    #[test]
    fn display_set() {
        use alloc::string::ToString;

        assert_eq!(
            (Platform::WindowsUniversal | Platform::WindowsDesktop).to_string(),
            "Windows.Desktop | Windows.Universal"
        );
        assert_eq!(EnumSet::<Platform>::empty().to_string(), "");
    }

    #[test]
    fn set_size() {
        assert_eq!(size_of::<EnumSet<Platform>>(), size_of::<u8>());
    }
}

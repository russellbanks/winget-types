use core::fmt;

use enumset::EnumSetType;

/// An OS architecture that an installer doesn't support.
///
/// This is separate from [`Architecture`](super::Architecture) because `neutral` isn't an OS
/// architecture.
///
/// A list of unsupported OS architectures is an [`EnumSet`](enumset::EnumSet), which serializes as
/// a list of names in the order of this enum. The WinGet schema doesn't allow a value to be listed
/// more than once. When deserializing, a repeated value is kept once rather than rejected, as with
/// most of this crate's other lists, so manifests that WinGet's validator would reject can still be
/// read.
#[derive(Debug, EnumSetType, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
// See `Capability` for why this is only set with the `serde` feature
#[cfg_attr(feature = "serde", enumset(serialize_repr = "list"))]
#[non_exhaustive]
pub enum UnsupportedOSArchitecture {
    X86,
    X64,
    Arm,
    Arm64,
}

impl UnsupportedOSArchitecture {
    /// Returns the architecture's name in a manifest, such as `x64`.
    #[must_use]
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::X86 => "x86",
            Self::X64 => "x64",
            Self::Arm => "arm",
            Self::Arm64 => "arm64",
        }
    }
}

impl AsRef<str> for UnsupportedOSArchitecture {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for UnsupportedOSArchitecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use enumset::EnumSet;
    #[cfg(feature = "serde")]
    use indoc::indoc;
    #[cfg(feature = "serde")]
    use rstest::rstest;

    use super::UnsupportedOSArchitecture;

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(
        EnumSet::all(),
        indoc! {"
            - x86
            - x64
            - arm
            - arm64
        "}
    )]
    #[case(
        EnumSet::empty(),
        indoc! {"
            []
        "}
    )]
    #[case(
        UnsupportedOSArchitecture::Arm | UnsupportedOSArchitecture::X86,
        indoc! {"
            - x86
            - arm
        "}
    )]
    #[case(
        EnumSet::only(UnsupportedOSArchitecture::X64),
        indoc! {"
            - x64
        "}
    )]
    fn serialize_unsupported_os_architectures(
        #[case] unsupported_arch: EnumSet<UnsupportedOSArchitecture>,
        #[case] expected: &str,
    ) {
        assert_eq!(serde_yaml::to_string(&unsupported_arch).unwrap(), expected);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(
        indoc! {"
            - x86
            - x64
            - arm
            - arm64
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
            - arm64
            - x64
        "},
        UnsupportedOSArchitecture::Arm64 | UnsupportedOSArchitecture::X64,
    )]
    #[case(
        indoc! {"
            - arm
        "},
        EnumSet::only(UnsupportedOSArchitecture::Arm)
    )]
    fn deserialize_unsupported_os_architectures(
        #[case] input: &str,
        #[case] expected: EnumSet<UnsupportedOSArchitecture>,
    ) {
        assert_eq!(
            serde_yaml::from_str::<EnumSet<UnsupportedOSArchitecture>>(input).unwrap(),
            expected
        );
    }

    /// The schema doesn't allow repeated values, but they're merged rather than rejected.
    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_merges_repeated_unsupported_os_architectures() {
        let input = indoc! {"
            - arm
            - x86
            - arm
        "};

        assert_eq!(
            serde_yaml::from_str::<EnumSet<UnsupportedOSArchitecture>>(input).unwrap(),
            UnsupportedOSArchitecture::Arm | UnsupportedOSArchitecture::X86
        );
    }

    /// `from_reader` can't lend out strings borrowed from its input.
    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_unsupported_os_architectures_from_reader() {
        let input = indoc! {"
            - x86
            - arm64
        "};

        assert_eq!(
            serde_yaml::from_reader::<_, EnumSet<UnsupportedOSArchitecture>>(input.as_bytes())
                .unwrap(),
            UnsupportedOSArchitecture::X86 | UnsupportedOSArchitecture::Arm64
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_unknown_unsupported_os_architecture() {
        use alloc::string::ToString;

        let error =
            serde_yaml::from_str::<EnumSet<UnsupportedOSArchitecture>>("- neutral").unwrap_err();

        assert!(
            error.to_string().contains(
                "unknown variant `neutral`, expected one of `x86`, `x64`, `arm`, `arm64`"
            ),
            "{error}"
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn unsupported_os_architectures_serialize_ordered() {
        let input = indoc! {"
            - arm64
            - arm
            - x64
            - x86
        "};

        let deserialized =
            serde_yaml::from_str::<EnumSet<UnsupportedOSArchitecture>>(input).unwrap();

        assert_eq!(
            serde_yaml::to_string(&deserialized).unwrap(),
            indoc! {"
                - x86
                - x64
                - arm
                - arm64
            "}
        );
    }

    #[test]
    fn display_set() {
        use alloc::string::ToString;

        assert_eq!(
            (UnsupportedOSArchitecture::Arm64 | UnsupportedOSArchitecture::X86).to_string(),
            "x86 | arm64"
        );
    }

    #[test]
    fn set_size() {
        assert_eq!(
            size_of::<EnumSet<UnsupportedOSArchitecture>>(),
            size_of::<u8>()
        );
    }
}

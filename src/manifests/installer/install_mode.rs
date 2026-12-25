use core::fmt;

use enumset::EnumSetType;

/// A mode that an installer can run in.
///
/// A list of install modes is an [`EnumSet`](enumset::EnumSet), which serializes as a list of names
/// in the order of this enum. The WinGet schema doesn't allow a value to be listed more than once.
/// When deserializing, a repeated value is kept once rather than rejected, as with most of this
/// crate's other lists, so manifests that WinGet's validator would reject can still be read.
#[derive(Debug, EnumSetType, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
// See `Capability` for why this is only set with the `serde` feature
#[cfg_attr(feature = "serde", enumset(serialize_repr = "list"))]
#[non_exhaustive]
pub enum InstallMode {
    Interactive,
    Silent,
    SilentWithProgress,
}

impl InstallMode {
    /// Returns the install mode as it's written in a manifest, such as `silentWithProgress`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Interactive => "interactive",
            Self::Silent => "silent",
            Self::SilentWithProgress => "silentWithProgress",
        }
    }
}

impl fmt::Display for InstallMode {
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

    use super::InstallMode;

    #[rstest]
    #[case(
        EnumSet::all(),
        indoc! {"
            - interactive
            - silent
            - silentWithProgress
        "}
    )]
    #[case(
        EnumSet::empty(),
        indoc! {"
            []
        "}
    )]
    #[case(
        InstallMode::SilentWithProgress | InstallMode::Silent,
        indoc! {"
            - silent
            - silentWithProgress
        "}
    )]
    #[case(
        EnumSet::only(InstallMode::Interactive),
        indoc! {"
            - interactive
        "}
    )]
    #[cfg(feature = "serde")]
    fn serialize_install_modes(#[case] modes: EnumSet<InstallMode>, #[case] expected: &str) {
        assert_eq!(serde_yaml::to_string(&modes).unwrap(), expected);
    }

    #[rstest]
    #[case(
        indoc! {"
            - interactive
            - silent
            - silentWithProgress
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
            - silentWithProgress
            - silent
        "},
        InstallMode::Silent | InstallMode::SilentWithProgress
    )]
    #[case(
        indoc! {"
            - interactive
        "},
        EnumSet::only(InstallMode::Interactive),
    )]
    #[cfg(feature = "serde")]
    fn deserialize_install_modes(#[case] input: &str, #[case] expected: EnumSet<InstallMode>) {
        assert_eq!(
            serde_yaml::from_str::<EnumSet<InstallMode>>(input).unwrap(),
            expected
        );
    }

    /// The schema doesn't allow repeated values, but they're merged rather than rejected.
    #[test]
    #[cfg(feature = "serde")]
    fn deserialize_merges_repeated_install_modes() {
        let input = indoc! {"
            - silent
            - interactive
            - silent
        "};

        assert_eq!(
            serde_yaml::from_str::<EnumSet<InstallMode>>(input).unwrap(),
            InstallMode::Silent | InstallMode::Interactive
        );
    }

    /// `from_reader` can't lend out strings borrowed from its input.
    #[test]
    #[cfg(feature = "serde")]
    fn deserialize_install_modes_from_reader() {
        let input = indoc! {"
            - silent
            - silentWithProgress
        "};

        assert_eq!(
            serde_yaml::from_reader::<_, EnumSet<InstallMode>>(input.as_bytes()).unwrap(),
            InstallMode::Silent | InstallMode::SilentWithProgress
        );
    }

    #[test]
    #[cfg(feature = "serde")]
    fn deserialize_unknown_install_mode() {
        use alloc::string::ToString;

        let error = serde_yaml::from_str::<EnumSet<InstallMode>>("- quiet").unwrap_err();

        assert!(
            error.to_string().contains(
                "unknown variant `quiet`, expected one of `interactive`, `silent`, `silentWithProgress`"
            ),
            "{error}"
        );
    }

    #[test]
    #[cfg(feature = "serde")]
    fn install_modes_serialize_ordered() {
        let input = indoc! {"
            - silentWithProgress
            - silent
            - interactive
        "};

        let deserialized = serde_yaml::from_str::<EnumSet<InstallMode>>(input).unwrap();

        assert_eq!(
            serde_yaml::to_string(&deserialized).unwrap(),
            indoc! {"
                - interactive
                - silent
                - silentWithProgress
            "}
        );
    }

    #[test]
    fn display_set() {
        use alloc::string::ToString;

        assert_eq!(
            (InstallMode::SilentWithProgress | InstallMode::Interactive).to_string(),
            "interactive | silentWithProgress"
        );
    }

    #[test]
    fn set_size() {
        assert_eq!(size_of::<EnumSet<InstallMode>>(), size_of::<u8>());
    }
}

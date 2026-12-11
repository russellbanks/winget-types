use core::fmt;

use bitflags::bitflags;

bitflags! {
    /// A list of supported installer modes internally represented as bit flags.
    ///
    /// The WinGet schema doesn't allow a value to be listed more than once. When deserializing,
    /// a repeated value is kept once rather than rejected, as with most of this crate's other
    /// lists, so manifests that WinGet's validator would reject can still be read.
    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
    pub struct InstallModes: u8 {
        const INTERACTIVE = 1;
        const SILENT = 1 << 1;
        const SILENT_WITH_PROGRESS = 1 << 2;
    }
}

#[cfg(feature = "serde")]
const INTERACTIVE: &str = "interactive";
#[cfg(feature = "serde")]
const SILENT: &str = "silent";
#[cfg(feature = "serde")]
const SILENT_WITH_PROGRESS: &str = "silentWithProgress";

impl fmt::Display for InstallModes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::INTERACTIVE => f.write_str("Interactive"),
            Self::SILENT => f.write_str("Silent"),
            Self::SILENT_WITH_PROGRESS => f.write_str("Silent with progress"),
            _ => bitflags::parser::to_writer(self, f),
        }
    }
}

#[cfg(feature = "serde")]
crate::utils::named_flags!(InstallModes, "a sequence of install mode strings", [
    INTERACTIVE => INTERACTIVE,
    SILENT => SILENT,
    SILENT_WITH_PROGRESS => SILENT_WITH_PROGRESS,
]);

#[cfg(test)]
mod tests {
    #[cfg(feature = "serde")]
    use indoc::indoc;
    #[cfg(feature = "serde")]
    use rstest::rstest;

    #[cfg(feature = "serde")]
    use super::InstallModes;

    #[rstest]
    #[case(
        InstallModes::all(),
        indoc! {"
            - interactive
            - silent
            - silentWithProgress
        "}
    )]
    #[case(
        InstallModes::empty(),
        indoc! {"
            []
        "}
    )]
    #[case(
        InstallModes::SILENT_WITH_PROGRESS | InstallModes::SILENT,
        indoc! {"
            - silent
            - silentWithProgress
        "}
    )]
    #[case(
        InstallModes::INTERACTIVE,
        indoc! {"
            - interactive
        "}
    )]
    #[cfg(feature = "serde")]
    fn serialize_install_modes(#[case] modes: InstallModes, #[case] expected: &str) {
        assert_eq!(serde_yaml::to_string(&modes).unwrap(), expected);
    }

    #[rstest]
    #[case(
        indoc! {"
            - interactive
            - silent
            - silentWithProgress
        "},
        InstallModes::all(),
    )]
    #[case(
        indoc! {"
            []
        "},
        InstallModes::empty()
    )]
    #[case(
        indoc! {"
            - silentWithProgress
            - silent
        "},
        InstallModes::SILENT | InstallModes::SILENT_WITH_PROGRESS
    )]
    #[case(
        indoc! {"
            - interactive
        "},
        InstallModes::INTERACTIVE,
    )]
    #[cfg(feature = "serde")]
    fn deserialize_install_modes(#[case] input: &str, #[case] expected: InstallModes) {
        assert_eq!(
            serde_yaml::from_str::<InstallModes>(input).unwrap(),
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
            serde_yaml::from_str::<InstallModes>(input).unwrap(),
            InstallModes::SILENT | InstallModes::INTERACTIVE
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
            serde_yaml::from_reader::<_, InstallModes>(input.as_bytes()).unwrap(),
            InstallModes::SILENT | InstallModes::SILENT_WITH_PROGRESS
        );
    }

    #[test]
    #[cfg(feature = "serde")]
    fn deserialize_unknown_install_mode() {
        use alloc::string::ToString;

        let error = serde_yaml::from_str::<InstallModes>("- quiet").unwrap_err();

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

        let deserialized = serde_yaml::from_str::<InstallModes>(input).unwrap();

        assert_eq!(
            serde_yaml::to_string(&deserialized).unwrap(),
            indoc! {"
                - interactive
                - silent
                - silentWithProgress
            "}
        );
    }
}

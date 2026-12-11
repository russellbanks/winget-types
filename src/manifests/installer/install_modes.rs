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
impl serde::Serialize for InstallModes {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeSeq;

        let mut seq = serializer.serialize_seq(Some(self.iter().count()))?;
        for mode in self.iter() {
            match mode {
                Self::INTERACTIVE => seq.serialize_element(INTERACTIVE)?,
                Self::SILENT => seq.serialize_element(SILENT)?,
                Self::SILENT_WITH_PROGRESS => seq.serialize_element(SILENT_WITH_PROGRESS)?,
                _ => {}
            }
        }
        seq.end()
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for InstallModes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use crate::utils::VariantSeed;

        struct InstallModesVisitor;

        impl<'de> serde::de::Visitor<'de> for InstallModesVisitor {
            type Value = InstallModes;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a sequence of install mode strings")
            }

            fn visit_seq<V>(self, mut seq: V) -> Result<Self::Value, V::Error>
            where
                V: serde::de::SeqAccess<'de>,
            {
                let mut modes = InstallModes::empty();

                let seed =
                    VariantSeed::new(&[INTERACTIVE, SILENT, SILENT_WITH_PROGRESS], |value| {
                        match value {
                            INTERACTIVE => Some(InstallModes::INTERACTIVE),
                            SILENT => Some(InstallModes::SILENT),
                            SILENT_WITH_PROGRESS => Some(InstallModes::SILENT_WITH_PROGRESS),
                            _ => None,
                        }
                    });

                // A repeated value is merged rather than rejected, as with most of the crate's
                // other lists
                while let Some(flag) = seq.next_element_seed(seed)? {
                    modes |= flag;
                }

                Ok(modes)
            }
        }

        deserializer.deserialize_seq(InstallModesVisitor)
    }
}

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

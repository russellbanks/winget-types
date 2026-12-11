use core::fmt;

use bitflags::bitflags;

bitflags! {
    /// A list of unsupported OS architectures internally represented as bit flags.
    ///
    /// The WinGet schema doesn't allow a value to be listed more than once. When deserializing,
    /// a repeated value is kept once rather than rejected, as with most of this crate's other
    /// lists, so manifests that WinGet's validator would reject can still be read.
    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
    pub struct UnsupportedOSArchitecture: u8 {
        const X86 = 1;
        const X64 = 1 << 1;
        const ARM = 1 << 2;
        const ARM64 = 1 << 3;
    }
}

const X86: &str = "x86";
const X64: &str = "x64";
const ARM: &str = "arm";
const ARM64: &str = "arm64";

impl fmt::Display for UnsupportedOSArchitecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::X86 => f.write_str(X86),
            Self::X64 => f.write_str(X64),
            Self::ARM => f.write_str(ARM),
            Self::ARM64 => f.write_str(ARM64),
            _ => bitflags::parser::to_writer(self, f),
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for UnsupportedOSArchitecture {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeSeq;

        let mut seq = serializer.serialize_seq(Some(self.iter().count()))?;
        for architecture in self.iter() {
            match architecture {
                Self::X86 => seq.serialize_element(X86)?,
                Self::X64 => seq.serialize_element(X64)?,
                Self::ARM => seq.serialize_element(ARM)?,
                Self::ARM64 => seq.serialize_element(ARM64)?,
                _ => {}
            }
        }
        seq.end()
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for UnsupportedOSArchitecture {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use crate::utils::VariantSeed;

        struct UnsupportedOSArchitectureVisitor;

        impl<'de> serde::de::Visitor<'de> for UnsupportedOSArchitectureVisitor {
            type Value = UnsupportedOSArchitecture;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a sequence of unsupported OS architectures")
            }

            fn visit_seq<V>(self, mut seq: V) -> Result<Self::Value, V::Error>
            where
                V: serde::de::SeqAccess<'de>,
            {
                let mut unsupported_os_architectures = UnsupportedOSArchitecture::empty();

                let seed = VariantSeed::new(&[X86, X64, ARM, ARM64], |value| match value {
                    X86 => Some(UnsupportedOSArchitecture::X86),
                    X64 => Some(UnsupportedOSArchitecture::X64),
                    ARM => Some(UnsupportedOSArchitecture::ARM),
                    ARM64 => Some(UnsupportedOSArchitecture::ARM64),
                    _ => None,
                });

                // A repeated value is merged rather than rejected, as with most of the crate's
                // other lists
                while let Some(flag) = seq.next_element_seed(seed)? {
                    unsupported_os_architectures |= flag;
                }

                Ok(unsupported_os_architectures)
            }
        }

        deserializer.deserialize_seq(UnsupportedOSArchitectureVisitor)
    }
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::UnsupportedOSArchitecture;

    #[rstest]
    #[case(
        UnsupportedOSArchitecture::all(),
        indoc! {"
            - x86
            - x64
            - arm
            - arm64
        "}
    )]
    #[case(
        UnsupportedOSArchitecture::empty(),
        indoc! {"
            []
        "}
    )]
    #[case(
        UnsupportedOSArchitecture::ARM | UnsupportedOSArchitecture::X86,
        indoc! {"
            - x86
            - arm
        "}
    )]
    #[case(
        UnsupportedOSArchitecture::X64,
        indoc! {"
            - x64
        "}
    )]
    fn serialize_unsupported_os_architectures(
        #[case] unsupported_arch: UnsupportedOSArchitecture,
        #[case] expected: &str,
    ) {
        assert_eq!(serde_yaml::to_string(&unsupported_arch).unwrap(), expected);
    }

    #[rstest]
    #[case(
        indoc! {"
            - x86
            - x64
            - arm
            - arm64
        "},
        UnsupportedOSArchitecture::all(),
    )]
    #[case(
        indoc! {"
            []
        "},
        UnsupportedOSArchitecture::empty()
    )]
    #[case(
        indoc! {"
            - arm64
            - x64
        "},
        UnsupportedOSArchitecture::ARM64 | UnsupportedOSArchitecture::X64,
    )]
    #[case(
        indoc! {"
            - arm
        "},
        UnsupportedOSArchitecture::ARM
    )]
    fn deserialize_unsupported_os_architectures(
        #[case] input: &str,
        #[case] expected: UnsupportedOSArchitecture,
    ) {
        assert_eq!(
            serde_yaml::from_str::<UnsupportedOSArchitecture>(input).unwrap(),
            expected
        );
    }

    /// The schema doesn't allow repeated values, but they're merged rather than rejected.
    #[test]
    fn deserialize_merges_repeated_unsupported_os_architectures() {
        let input = indoc! {"
            - arm
            - x86
            - arm
        "};

        assert_eq!(
            serde_yaml::from_str::<UnsupportedOSArchitecture>(input).unwrap(),
            UnsupportedOSArchitecture::ARM | UnsupportedOSArchitecture::X86
        );
    }

    /// `from_reader` can't lend out strings borrowed from its input.
    #[test]
    fn deserialize_unsupported_os_architectures_from_reader() {
        let input = indoc! {"
            - x86
            - arm64
        "};

        assert_eq!(
            serde_yaml::from_reader::<_, UnsupportedOSArchitecture>(input.as_bytes()).unwrap(),
            UnsupportedOSArchitecture::X86 | UnsupportedOSArchitecture::ARM64
        );
    }

    #[test]
    fn deserialize_unknown_unsupported_os_architecture() {
        use alloc::string::ToString;

        let error = serde_yaml::from_str::<UnsupportedOSArchitecture>("- neutral").unwrap_err();

        assert!(
            error.to_string().contains(
                "unknown variant `neutral`, expected one of `x86`, `x64`, `arm`, `arm64`"
            ),
            "{error}"
        );
    }

    #[test]
    fn unsupported_arguments_serialize_ordered() {
        let input = indoc! {"
            - arm64
            - arm
            - x64
            - x86
        "};

        let deserialized = serde_yaml::from_str::<UnsupportedOSArchitecture>(input).unwrap();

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
}

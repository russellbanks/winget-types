use core::fmt;

use bitflags::bitflags;

bitflags! {
    /// A list of unsupported arguments internally represented as bit flags.
    ///
    /// The WinGet schema doesn't allow a value to be listed more than once. When deserializing,
    /// a repeated value is kept once rather than rejected, as with most of this crate's other
    /// lists, so manifests that WinGet's validator would reject can still be read.
    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
    pub struct UnsupportedArguments: u8 {
        const LOG = 1;
        const LOCATION = 1 << 1;
    }
}

const LOG: &str = "log";
const LOCATION: &str = "location";

impl fmt::Display for UnsupportedArguments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::LOG => f.write_str(LOG),
            Self::LOCATION => f.write_str(LOCATION),
            _ => bitflags::parser::to_writer(self, f),
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for UnsupportedArguments {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeSeq;

        let mut seq = serializer.serialize_seq(Some(self.iter().count()))?;
        for unsupported_argument in self.iter() {
            match unsupported_argument {
                Self::LOG => seq.serialize_element(LOG)?,
                Self::LOCATION => seq.serialize_element(LOCATION)?,
                _ => {}
            }
        }
        seq.end()
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for UnsupportedArguments {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use crate::utils::VariantSeed;

        struct UnsupportedArgumentsVisitor;

        impl<'de> serde::de::Visitor<'de> for UnsupportedArgumentsVisitor {
            type Value = UnsupportedArguments;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a sequence of unsupported arguments")
            }

            fn visit_seq<V>(self, mut seq: V) -> Result<Self::Value, V::Error>
            where
                V: serde::de::SeqAccess<'de>,
            {
                let mut unsupported_arguments = UnsupportedArguments::empty();

                let seed = VariantSeed::new(&[LOG, LOCATION], |value| match value {
                    LOG => Some(UnsupportedArguments::LOG),
                    LOCATION => Some(UnsupportedArguments::LOCATION),
                    _ => None,
                });

                // A repeated value is merged rather than rejected, as with most of the crate's
                // other lists
                while let Some(flag) = seq.next_element_seed(seed)? {
                    unsupported_arguments |= flag;
                }

                Ok(unsupported_arguments)
            }
        }

        deserializer.deserialize_seq(UnsupportedArgumentsVisitor)
    }
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::UnsupportedArguments;

    #[rstest]
    #[case(
        UnsupportedArguments::all(),
        indoc! {"
            - log
            - location
        "}
    )]
    #[case(
        UnsupportedArguments::empty(),
        indoc! {"
            []
        "}
    )]
    #[case(
        UnsupportedArguments::LOG,
        indoc! {"
            - log
        "}
    )]
    #[case(
        UnsupportedArguments::LOCATION,
        indoc! {"
            - location
        "}
    )]
    fn serialize_unsupported_arguments(
        #[case] unsupported_args: UnsupportedArguments,
        #[case] expected: &str,
    ) {
        assert_eq!(serde_yaml::to_string(&unsupported_args).unwrap(), expected);
    }

    #[rstest]
    #[case(
        indoc! {"
            - log
            - location
        "},
        UnsupportedArguments::all(),
    )]
    #[case(
        indoc! {"
            []
        "},
        UnsupportedArguments::empty()
    )]
    #[case(
        indoc! {"
            - log
        "},
        UnsupportedArguments::LOG,
    )]
    #[case(
        indoc! {"
            - location
        "},
        UnsupportedArguments::LOCATION
    )]
    fn deserialize_unsupported_arguments(
        #[case] input: &str,
        #[case] expected: UnsupportedArguments,
    ) {
        assert_eq!(
            serde_yaml::from_str::<UnsupportedArguments>(input).unwrap(),
            expected
        );
    }

    /// The schema doesn't allow repeated values, but they're merged rather than rejected.
    #[test]
    fn deserialize_merges_repeated_unsupported_arguments() {
        let input = indoc! {"
            - location
            - log
            - location
        "};

        assert_eq!(
            serde_yaml::from_str::<UnsupportedArguments>(input).unwrap(),
            UnsupportedArguments::all()
        );
    }

    /// `from_reader` can't lend out strings borrowed from its input.
    #[test]
    fn deserialize_unsupported_arguments_from_reader() {
        let input = indoc! {"
            - log
            - location
        "};

        assert_eq!(
            serde_yaml::from_reader::<_, UnsupportedArguments>(input.as_bytes()).unwrap(),
            UnsupportedArguments::all()
        );
    }

    #[test]
    fn deserialize_unknown_unsupported_argument() {
        use alloc::string::ToString;

        let error = serde_yaml::from_str::<UnsupportedArguments>("- silent").unwrap_err();

        assert!(
            error
                .to_string()
                .contains("unknown variant `silent`, expected `log` or `location`"),
            "{error}"
        );
    }

    #[test]
    fn unsupported_arguments_serialize_ordered() {
        let input = indoc! {"
            - location
            - log
        "};

        let deserialized = serde_yaml::from_str::<UnsupportedArguments>(input).unwrap();

        assert_eq!(
            serde_yaml::to_string(&deserialized).unwrap(),
            indoc! {"
                - log
                - location
            "}
        );
    }
}

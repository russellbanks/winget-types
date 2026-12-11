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
crate::utils::named_flags!(UnsupportedArguments, "a sequence of unsupported arguments", [
    LOG => LOG,
    LOCATION => LOCATION,
]);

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

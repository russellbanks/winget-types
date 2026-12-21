use core::fmt;

use enumset::EnumSetType;

/// An installer argument that an installer doesn't support.
///
/// A list of unsupported arguments is an [`EnumSet`](enumset::EnumSet), which serializes as a list
/// of names in the order of this enum. The WinGet schema doesn't allow a value to be listed more
/// than once. When deserializing, a repeated value is kept once rather than rejected, as with most
/// of this crate's other lists, so manifests that WinGet's validator would reject can still be
/// read.
#[derive(Debug, EnumSetType, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
// See `Capability` for why this is only set with the `serde` feature
#[cfg_attr(feature = "serde", enumset(serialize_repr = "list"))]
#[non_exhaustive]
pub enum UnsupportedArgument {
    Log,
    Location,
}

impl UnsupportedArgument {
    /// Returns the argument's name in a manifest, such as `log`.
    #[must_use]
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Log => "log",
            Self::Location => "location",
        }
    }
}

impl AsRef<str> for UnsupportedArgument {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for UnsupportedArgument {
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

    use super::UnsupportedArgument;

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(
        EnumSet::all(),
        indoc! {"
            - log
            - location
        "}
    )]
    #[case(
        EnumSet::empty(),
        indoc! {"
            []
        "}
    )]
    #[case(
        EnumSet::only(UnsupportedArgument::Log),
        indoc! {"
            - log
        "}
    )]
    #[case(
        EnumSet::only(UnsupportedArgument::Location),
        indoc! {"
            - location
        "}
    )]
    fn serialize_unsupported_arguments(
        #[case] unsupported_args: EnumSet<UnsupportedArgument>,
        #[case] expected: &str,
    ) {
        assert_eq!(serde_yaml::to_string(&unsupported_args).unwrap(), expected);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(
        indoc! {"
            - log
            - location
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
            - log
        "},
        EnumSet::only(UnsupportedArgument::Log),
    )]
    #[case(
        indoc! {"
            - location
        "},
        EnumSet::only(UnsupportedArgument::Location)
    )]
    fn deserialize_unsupported_arguments(
        #[case] input: &str,
        #[case] expected: EnumSet<UnsupportedArgument>,
    ) {
        assert_eq!(
            serde_yaml::from_str::<EnumSet<UnsupportedArgument>>(input).unwrap(),
            expected
        );
    }

    /// The schema doesn't allow repeated values, but they're merged rather than rejected.
    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_merges_repeated_unsupported_arguments() {
        let input = indoc! {"
            - location
            - log
            - location
        "};

        assert_eq!(
            serde_yaml::from_str::<EnumSet<UnsupportedArgument>>(input).unwrap(),
            EnumSet::all()
        );
    }

    /// `from_reader` can't lend out strings borrowed from its input.
    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_unsupported_arguments_from_reader() {
        let input = indoc! {"
            - log
            - location
        "};

        assert_eq!(
            serde_yaml::from_reader::<_, EnumSet<UnsupportedArgument>>(input.as_bytes()).unwrap(),
            EnumSet::all()
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_unknown_unsupported_argument() {
        use alloc::string::ToString;

        let error = serde_yaml::from_str::<EnumSet<UnsupportedArgument>>("- silent").unwrap_err();

        assert!(
            error
                .to_string()
                .contains("unknown variant `silent`, expected `log` or `location`"),
            "{error}"
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn unsupported_arguments_serialize_ordered() {
        let input = indoc! {"
            - location
            - log
        "};

        let deserialized = serde_yaml::from_str::<EnumSet<UnsupportedArgument>>(input).unwrap();

        assert_eq!(
            serde_yaml::to_string(&deserialized).unwrap(),
            indoc! {"
                - log
                - location
            "}
        );
    }

    #[test]
    fn display_set() {
        use alloc::string::ToString;

        assert_eq!(
            (UnsupportedArgument::Location | UnsupportedArgument::Log).to_string(),
            "log | location"
        );
    }

    #[test]
    fn set_size() {
        assert_eq!(size_of::<EnumSet<UnsupportedArgument>>(), size_of::<u8>());
    }
}

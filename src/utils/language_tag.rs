use core::{cmp::Ordering, fmt, str::FromStr};

use compact_str::ToCompactString;
use icu_locale::{LanguageIdentifier, ParseError, langid};
use thiserror::Error;

/// The language of a locale manifest or an installer, such as `en-US`.
///
/// This is a [`LanguageIdentifier`] that can be ordered and that follows the manifest schema, which
/// only allows letters and hyphens and at most 20 characters. A region that's a number, such as the
/// `419` of `es-419`, isn't allowed.
///
/// # Examples
///
/// ```
/// use winget_types::{LanguageTag, LanguageTagError};
///
/// let tag = "zh-Hant-TW".parse::<LanguageTag>()?;
/// assert_eq!(tag.language().as_str(), "zh");
///
/// assert_eq!(
///     "es-419".parse::<LanguageTag>(),
///     Err(LanguageTagError::InvalidCharacter('4'))
/// );
/// # Ok::<(), LanguageTagError>(())
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[repr(transparent)]
pub struct LanguageTag(LanguageIdentifier);

/// The error returned when a value isn't a valid [`LanguageTag`].
#[derive(Clone, Copy, Debug, Error, PartialEq)]
#[non_exhaustive]
pub enum LanguageTagError {
    #[error("language tag must only have letters and hyphens but contains {_0:?}")]
    InvalidCharacter(char),
    #[error(
        "language tag must not have more than {} characters but has {_0}",
        LanguageTag::MAX_CHAR_LENGTH
    )]
    TooLong(usize),
    #[error("language tag is invalid: {0}")]
    Invalid(#[from] ParseError),
}

impl LanguageTag {
    /// The maximum number of characters in the language tag.
    pub const MAX_CHAR_LENGTH: usize = 20;

    /// Creates a new `LanguageTag` from a [`LanguageIdentifier`].
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the language identifier has a digit or is more than 20 characters long.
    pub fn new(language: LanguageIdentifier) -> Result<Self, LanguageTagError> {
        // A valid tag is short enough that this doesn't allocate
        let tag = language.to_compact_string();

        if let Some(invalid) = tag
            .chars()
            .find(|char| !char.is_ascii_alphabetic() && *char != '-')
        {
            return Err(LanguageTagError::InvalidCharacter(invalid));
        }

        // Every character is ASCII at this point, so the byte length is the character length
        if tag.len() > Self::MAX_CHAR_LENGTH {
            return Err(LanguageTagError::TooLong(tag.len()));
        }

        Ok(Self(language))
    }

    /// Returns the language subtag, such as `en` in `en-US`.
    #[must_use]
    #[inline]
    pub fn language(&self) -> icu_locale::subtags::Language {
        self.0.language
    }

    /// Returns the script subtag, such as `Hant` in `zh-Hant-TW`, if there is one.
    #[must_use]
    #[inline]
    pub fn script(&self) -> Option<icu_locale::subtags::Script> {
        self.0.script
    }

    /// Returns the region subtag, such as `US` in `en-US`, if there is one.
    #[must_use]
    #[inline]
    pub fn region(&self) -> Option<icu_locale::subtags::Region> {
        self.0.region
    }
}

impl Default for LanguageTag {
    fn default() -> Self {
        Self(langid!("en-US"))
    }
}

impl fmt::Display for LanguageTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for LanguageTag {
    type Err = LanguageTagError;

    fn from_str(source: &str) -> Result<Self, Self::Err> {
        Self::new(source.parse()?)
    }
}

impl PartialOrd for LanguageTag {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for LanguageTag {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl PartialEq<LanguageIdentifier> for LanguageTag {
    fn eq(&self, other: &LanguageIdentifier) -> bool {
        self.0.eq(other)
    }
}

impl PartialOrd<LanguageIdentifier> for LanguageTag {
    fn partial_cmp(&self, other: &LanguageIdentifier) -> Option<Ordering> {
        Some(self.0.total_cmp(other))
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for LanguageTag {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        crate::utils::deserialize_from_str(deserializer)
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use icu_locale::langid;
    use rstest::rstest;

    use super::{LanguageTag, LanguageTagError};

    #[rstest]
    fn valid_language_tag(
        #[values(
            "en",
            "und",
            "en-US",
            "zh-Hant-TW",
            "ca-valencia",
            "zho-Hant-abcde-fghij"
        )]
        tag: &str,
    ) {
        assert_eq!(tag.parse::<LanguageTag>().unwrap().to_string(), tag);
    }

    #[rstest]
    #[case::digit_in_region(
        "es-419",
        "language tag must only have letters and hyphens but contains '4'"
    )]
    #[case::digit_in_variant(
        "sl-1994",
        "language tag must only have letters and hyphens but contains '1'"
    )]
    #[case::too_long(
        "zho-Hant-abcde-fghijk",
        "language tag must not have more than 20 characters but has 21"
    )]
    fn breaks_schema_rule(#[case] tag: &str, #[case] expected: &str) {
        let error = tag.parse::<LanguageTag>().unwrap_err();

        assert_eq!(error.to_string(), expected);
    }

    #[rstest]
    fn invalid_language_identifier(#[values("", "e", "english language", "en-")] tag: &str) {
        let message = tag.parse::<LanguageTag>().unwrap_err().to_string();

        assert!(
            message.starts_with("language tag is invalid: "),
            "{message}"
        );
    }

    #[test]
    fn new_checks_schema() {
        assert!(LanguageTag::new(langid!("en-US")).is_ok());
        assert_eq!(
            LanguageTag::new(langid!("es-419")),
            Err(LanguageTagError::InvalidCharacter('4'))
        );
    }

    #[test]
    fn language_identifier_partial_eq() {
        assert_eq!(
            LanguageTag::new(langid!("en-US")).unwrap(),
            langid!("en-US")
        );
    }

    #[cfg(feature = "serde")]
    #[rstest]
    fn deserialize_checks_schema(#[values("es-419", "zho-Hant-abcde-fghijk")] tag: &str) {
        let expected = tag.parse::<LanguageTag>().unwrap_err().to_string();
        let error = serde_yaml::from_str::<LanguageTag>(tag).unwrap_err();

        assert!(error.to_string().contains(&expected), "{error}");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trip() {
        let tag = serde_yaml::from_str::<LanguageTag>("zh-Hant-TW").unwrap();

        assert_eq!(serde_yaml::to_string(&tag).unwrap(), "zh-Hant-TW\n");
    }
}

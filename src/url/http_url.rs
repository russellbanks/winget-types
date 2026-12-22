use core::{fmt, ops::Deref, str::FromStr};

use thiserror::Error;
use url::{ParseError, Url};

/// An `http` or `https` URL of at most 2048 characters, as the manifest schema requires of every
/// URL.
///
/// Percent-escapes are kept as they're written and never decoded, since a server can treat an
/// escaped character differently from the character itself. A server can read `%2B` in a path as
/// `+` but a literal `+` as a space, so decoding `%2B` could point the URL at a file that doesn't
/// exist. The only changes are those of the [URL Standard] that [`Url`] follows, such as
/// lowercasing the scheme and host, which don't change the resource that the URL names.
///
/// The 2048 characters are counted as the URL is written, as the manifest schema counts them.
/// [`Url`] can write a URL longer than it was read: it adds a `/` to an empty path, writes an
/// international domain name in punycode, and percent-encodes spaces and non-ASCII characters. So
/// a URL read from a manifest the schema accepts is accepted here too, even if it would be written
/// back with more than 2048 characters.
///
/// The URL can be read through [`Deref`] but not changed in place, since a change could break the
/// rules above. Make a new `HttpUrl` instead.
///
/// ```compile_fail
/// use winget_types::url::HttpUrl;
///
/// let mut url = "https://example.com".parse::<HttpUrl>().unwrap();
/// url.set_scheme("ftp");
/// ```
///
/// # Examples
///
/// ```
/// use winget_types::url::{HttpUrl, HttpUrlError};
///
/// let url = "https://example.com/v1.0%2B1/app.exe".parse::<HttpUrl>()?;
/// assert_eq!(url.as_str(), "https://example.com/v1.0%2B1/app.exe");
/// assert_eq!(url.host_str(), Some("example.com"));
///
/// assert_eq!(
///     "ftp://example.com/app.exe".parse::<HttpUrl>(),
///     Err(HttpUrlError::Scheme)
/// );
/// # Ok::<(), HttpUrlError>(())
/// ```
///
/// [URL Standard]: https://url.spec.whatwg.org/
#[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(transparent)]
pub struct HttpUrl(Url);

/// The error returned when a value isn't a valid [`HttpUrl`].
#[derive(Debug, Error, Eq, PartialEq)]
#[non_exhaustive]
pub enum HttpUrlError {
    #[error("URL must start with `http://` or `https://`")]
    Scheme,
    #[error("URL must not have more than {} characters", HttpUrl::MAX_CHAR_LENGTH)]
    TooLong,
    #[error("URL is invalid: {0}")]
    Invalid(#[from] ParseError),
}

impl HttpUrl {
    /// The maximum number of characters in an [`HttpUrl`].
    pub const MAX_CHAR_LENGTH: usize = 2048;

    /// Creates a new `HttpUrl` from any type that implements `AsRef<str>`.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the URL:
    /// 1. Doesn't start with `http://` or `https://`, in any case
    /// 2. Has more than 2048 characters as it's written
    /// 3. Isn't a valid URL, such as one without a host
    pub fn new<T: AsRef<str>>(url: T) -> Result<Self, HttpUrlError> {
        let url = url.as_ref();

        if !has_http_scheme(url) {
            return Err(HttpUrlError::Scheme);
        }

        if url.chars().count() > Self::MAX_CHAR_LENGTH {
            return Err(HttpUrlError::TooLong);
        }

        // The scheme check above means the parsed scheme is `http` or `https`
        Ok(Self(Url::parse(url)?))
    }

    /// Returns the serialization of this URL.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Returns the [`Url`].
    #[must_use]
    #[inline]
    pub const fn as_url(&self) -> &Url {
        &self.0
    }

    /// Returns the [`Url`], consuming the `HttpUrl`.
    #[must_use]
    #[inline]
    pub fn into_url(self) -> Url {
        self.0
    }
}

/// Returns true if a string starts with `http://` or `https://`, ignoring ASCII case, as the
/// manifest schema's `^([Hh][Tt][Tt][Pp][Ss]?)://` pattern requires.
fn has_http_scheme(url: &str) -> bool {
    ["http://", "https://"].iter().any(|prefix| {
        url.get(..prefix.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
    })
}

impl TryFrom<Url> for HttpUrl {
    type Error = HttpUrlError;

    /// Checks that a [`Url`] has an `http` or `https` scheme and that its serialization has at
    /// most 2048 characters, since there's no written form to count.
    fn try_from(url: Url) -> Result<Self, Self::Error> {
        if !matches!(url.scheme(), "http" | "https") {
            return Err(HttpUrlError::Scheme);
        }

        // A serialized URL is ASCII, so its length in bytes is its length in characters
        if url.as_str().len() > Self::MAX_CHAR_LENGTH {
            return Err(HttpUrlError::TooLong);
        }

        Ok(Self(url))
    }
}

impl From<HttpUrl> for Url {
    #[inline]
    fn from(url: HttpUrl) -> Self {
        url.0
    }
}

impl AsRef<str> for HttpUrl {
    #[inline]
    fn as_ref(&self) -> &str {
        self.0.as_str()
    }
}

impl AsRef<Url> for HttpUrl {
    #[inline]
    fn as_ref(&self) -> &Url {
        &self.0
    }
}

impl Default for HttpUrl {
    fn default() -> Self {
        Self(Url::parse("https://example.com").unwrap_or_else(|_| unreachable!()))
    }
}

impl Deref for HttpUrl {
    type Target = Url;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl fmt::Display for HttpUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for HttpUrl {
    type Err = HttpUrlError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for HttpUrl {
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
    use alloc::{format, string::String};

    use rstest::rstest;
    use url::{ParseError, Url};

    use super::{HttpUrl, HttpUrlError};

    fn url_of_length(length: usize) -> String {
        let base = "https://example.com/";
        format!("{base}{}", "a".repeat(length - base.len()))
    }

    #[rstest]
    #[case::plus("https://example.com/v1.0%2Bbuild/app.exe")]
    #[case::at("https://example.com/%40scope/app.exe")]
    #[case::parentheses("https://example.com/app%28x64%29.exe")]
    #[case::unreserved("https://example.com/%7Euser/app%2Dv1.exe")]
    #[case::hash("https://example.com/file%23v2.exe")]
    #[case::question_mark("https://example.com/file%3Fv2.exe")]
    #[case::slash("https://example.com/a%2Fb.exe")]
    #[case::percent("https://example.com/a%2541.exe")]
    #[case::space("https://example.com/my%20app.exe")]
    #[case::invalid_utf8("https://example.com/a%FF.exe")]
    #[case::query("https://example.com/app.exe?a=b%26c%3Dd%2Be")]
    fn keeps_escapes(#[case] input: &str) {
        assert_eq!(input.parse::<HttpUrl>().unwrap().as_str(), input);
    }

    #[test]
    fn hash_escape_does_not_become_fragment() {
        let url = "https://example.com/file%23v2.exe"
            .parse::<HttpUrl>()
            .unwrap();
        assert_eq!(url.fragment(), None);
        assert_eq!(url.path(), "/file%23v2.exe");
    }

    #[rstest]
    #[case::http("http://example.com/app.exe", "http://example.com/app.exe")]
    #[case::uppercase_scheme("HTTPS://example.com/app.exe", "https://example.com/app.exe")]
    #[case::mixed_case_scheme("hTtP://example.com/app.exe", "http://example.com/app.exe")]
    fn accepts_http_schemes_in_any_case(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(input.parse::<HttpUrl>().unwrap().as_str(), expected);
    }

    #[rstest]
    #[case::ftp("ftp://example.com/app.exe")]
    #[case::file("file:///C:/app.exe")]
    #[case::mailto("mailto:support@example.com")]
    #[case::no_slashes("https:example.com/app.exe")]
    #[case::no_scheme("example.com/app.exe")]
    #[case::leading_space(" https://example.com/app.exe")]
    #[case::empty("")]
    fn rejects_other_schemes(#[case] input: &str) {
        assert_eq!(input.parse::<HttpUrl>(), Err(HttpUrlError::Scheme));
    }

    #[test]
    fn rejects_url_without_host() {
        assert_eq!(
            "https://".parse::<HttpUrl>(),
            Err(HttpUrlError::Invalid(ParseError::EmptyHost))
        );
    }

    #[test]
    fn max_length() {
        let url = url_of_length(HttpUrl::MAX_CHAR_LENGTH);
        assert_eq!(url.parse::<HttpUrl>().unwrap().as_str(), url);

        assert_eq!(
            url_of_length(HttpUrl::MAX_CHAR_LENGTH + 1).parse::<HttpUrl>(),
            Err(HttpUrlError::TooLong)
        );
    }

    #[test]
    fn counts_characters_not_bytes() {
        // Each `é` is two bytes
        let base = "https://example.com/";
        let url = format!(
            "{base}{}",
            "é".repeat(HttpUrl::MAX_CHAR_LENGTH - base.len())
        );
        assert_eq!(url.chars().count(), HttpUrl::MAX_CHAR_LENGTH);
        assert!(url.parse::<HttpUrl>().is_ok());

        let url = format!("{url}é");
        assert_eq!(url.parse::<HttpUrl>(), Err(HttpUrlError::TooLong));
    }

    #[rstest]
    #[case::empty_path_gains_slash("https://example.com?")]
    #[case::idn_becomes_punycode("https://bücher.example/")]
    #[case::non_ascii_is_percent_encoded("https://example.com/é")]
    #[case::space_is_percent_encoded("https://example.com/a b")]
    fn counts_length_as_written(#[case] start: &str) {
        let url = format!(
            "{start}{}",
            "a".repeat(HttpUrl::MAX_CHAR_LENGTH - start.chars().count())
        );
        assert_eq!(url.chars().count(), HttpUrl::MAX_CHAR_LENGTH);

        let parsed = url.parse::<HttpUrl>().unwrap();
        assert!(parsed.as_str().len() > HttpUrl::MAX_CHAR_LENGTH);
    }

    #[test]
    fn try_from_url() {
        let url = Url::parse("https://example.com/app.exe").unwrap();
        assert_eq!(HttpUrl::try_from(url.clone()).unwrap().into_url(), url);

        assert_eq!(
            HttpUrl::try_from(Url::parse("ftp://example.com/app.exe").unwrap()),
            Err(HttpUrlError::Scheme)
        );
        assert_eq!(
            HttpUrl::try_from(Url::parse(&url_of_length(HttpUrl::MAX_CHAR_LENGTH + 1)).unwrap()),
            Err(HttpUrlError::TooLong)
        );
    }

    #[test]
    fn default_is_valid() {
        let url = HttpUrl::default();
        assert_eq!(url.as_str().parse::<HttpUrl>(), Ok(url));
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case("https://example.com/v1.0%2Bbuild/app.exe")]
    #[case("https://example.com/file%23v2.exe")]
    fn serde_round_trip(#[case] input: &str) {
        let url = serde_yaml::from_str::<HttpUrl>(input).unwrap();
        assert_eq!(url, input.parse::<HttpUrl>().unwrap());
        assert_eq!(serde_yaml::to_string(&url).unwrap().trim_end(), input);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_other_schemes() {
        assert!(serde_yaml::from_str::<HttpUrl>("ftp://example.com/app.exe").is_err());
    }
}

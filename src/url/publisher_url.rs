use core::{fmt, str::FromStr};

use super::{HttpUrl, HttpUrlError};

/// The URL of the home page of a package's publisher.
#[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct PublisherUrl(HttpUrl);

impl PublisherUrl {
    /// Returns the serialization of this URL.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl AsRef<str> for PublisherUrl {
    fn as_ref(&self) -> &str {
        self.0.as_ref()
    }
}

impl fmt::Display for PublisherUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for PublisherUrl {
    type Err = HttpUrlError;

    fn from_str(src: &str) -> Result<Self, HttpUrlError> {
        HttpUrl::from_str(src).map(Self)
    }
}

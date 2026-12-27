use core::{fmt, str::FromStr};

use super::{HttpUrl, HttpUrlError};

/// The URL of the support page of a package's publisher.
#[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct PublisherSupportUrl(HttpUrl);

impl PublisherSupportUrl {
    /// Returns the serialization of this URL.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl AsRef<str> for PublisherSupportUrl {
    fn as_ref(&self) -> &str {
        self.0.as_ref()
    }
}

impl fmt::Display for PublisherSupportUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for PublisherSupportUrl {
    type Err = HttpUrlError;

    #[inline]
    fn from_str(src: &str) -> Result<Self, Self::Err> {
        HttpUrl::from_str(src).map(Self)
    }
}

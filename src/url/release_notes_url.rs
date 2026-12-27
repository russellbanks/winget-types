use core::{fmt, str::FromStr};

use super::{HttpUrl, HttpUrlError};

/// The URL of the release notes of a package version.
#[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ReleaseNotesUrl(HttpUrl);

impl ReleaseNotesUrl {
    /// Returns the serialization of this URL.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl AsRef<str> for ReleaseNotesUrl {
    fn as_ref(&self) -> &str {
        self.0.as_ref()
    }
}

impl fmt::Display for ReleaseNotesUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for ReleaseNotesUrl {
    type Err = HttpUrlError;

    #[inline]
    fn from_str(src: &str) -> Result<Self, Self::Err> {
        HttpUrl::from_str(src).map(Self)
    }
}

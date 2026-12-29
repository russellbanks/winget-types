use core::{fmt, str::FromStr};

use thiserror::Error;

/// The kind of authentication needed to download or install a package.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub enum AuthenticationType {
    #[default]
    None,
    MicrosoftEntraId,
    MicrosoftEntraIdForAzureBlobStorage,
}

const NONE: &str = "none";
const MICROSOFT_ENTRA_ID: &str = "microsoftEntraId";
const MICROSOFT_ENTRA_ID_FOR_AZURE_BLOB_STORAGE: &str = "microsoftEntraIdForAzureBlobStorage";

impl AuthenticationType {
    /// Returns the authentication type as it's written in a manifest, such as `microsoftEntraId`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => NONE,
            Self::MicrosoftEntraId => MICROSOFT_ENTRA_ID,
            Self::MicrosoftEntraIdForAzureBlobStorage => MICROSOFT_ENTRA_ID_FOR_AZURE_BLOB_STORAGE,
        }
    }
}

impl fmt::Display for AuthenticationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

/// The error returned when a value isn't a valid [`AuthenticationType`].
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[error(
    "authentication type must be `{NONE}`, `{MICROSOFT_ENTRA_ID}` or `{MICROSOFT_ENTRA_ID_FOR_AZURE_BLOB_STORAGE}`"
)]
#[non_exhaustive]
pub struct ParseAuthenticationTypeError;

impl FromStr for AuthenticationType {
    type Err = ParseAuthenticationTypeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            NONE => Ok(Self::None),
            MICROSOFT_ENTRA_ID => Ok(Self::MicrosoftEntraId),
            MICROSOFT_ENTRA_ID_FOR_AZURE_BLOB_STORAGE => {
                Ok(Self::MicrosoftEntraIdForAzureBlobStorage)
            }
            _ => Err(ParseAuthenticationTypeError),
        }
    }
}

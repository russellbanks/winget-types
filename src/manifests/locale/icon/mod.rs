mod file_type;
mod resolution;
mod theme;

pub use file_type::IconFileType;
pub use resolution::IconResolution;
pub use theme::IconTheme;

use crate::{BoundedVec, Sha256String, url::HttpUrl};

/// A list of up to 1024 [`Icon`]s, the most that a manifest can have.
pub type Icons = BoundedVec<Icon, 1024>;

/// An icon for the package.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct Icon {
    /// The url of the hosted icon file
    #[cfg_attr(feature = "serde", serde(rename = "IconUrl"))]
    pub url: HttpUrl,
    /// The icon file type
    #[cfg_attr(feature = "serde", serde(rename = "IconFileType"))]
    pub file_type: IconFileType,
    /// Optional icon resolution
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "IconResolution",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub resolution: Option<IconResolution>,
    /// Optional icon theme
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "IconTheme",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub theme: Option<IconTheme>,
    /// Optional Sha256 of the icon file
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "IconSha256",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub sha256: Option<Sha256String>,
}

impl Icon {
    /// Creates a new [`Icon`] from a [`HttpUrl`] and an [`IconFileType`].
    #[must_use]
    pub fn new(url: HttpUrl, file_type: IconFileType) -> Self {
        Self {
            url,
            file_type,
            resolution: None,
            theme: None,
            sha256: None,
        }
    }
}

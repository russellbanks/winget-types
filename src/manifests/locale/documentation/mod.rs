mod label;

pub use label::{DocumentLabel, DocumentLabelError};

use crate::url::HttpUrl;

/// A link to documentation for the package, such as a user guide.
#[derive(Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct Documentation {
    /// The label of the documentation for providing software guides such as manuals and
    /// troubleshooting URLs.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "DocumentLabel",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub label: Option<DocumentLabel>,

    /// The URL for a documentation.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "DocumentUrl",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub url: Option<HttpUrl>,
}

impl Documentation {
    /// Returns `true` if all fields of the `Documentation` are empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::locale::{Documentation, DocumentLabel};
    ///
    /// let mut documentation = Documentation::default();
    /// assert!(documentation.is_empty());
    ///
    /// documentation.label = Some(DocumentLabel::new("Label").unwrap());
    /// assert!(!documentation.is_empty());
    /// ```
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.label.is_none() && self.url.is_none()
    }
}

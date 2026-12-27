use crate::{BoundedString, BoundedVec, url::HttpUrl};

/// The label of an [`Agreement`], with up to 100 characters.
pub type AgreementLabel = BoundedString<100>;

/// The text of an [`Agreement`], with up to 10,000 characters.
pub type AgreementText = BoundedString<10_000>;

/// A list of up to 128 [`Agreement`]s, the most that a manifest can have.
pub type Agreements = BoundedVec<Agreement, 128>;

/// An agreement that a user accepts by installing the package, such as a license agreement.
#[derive(Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct Agreement {
    /// The label for a package agreement.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "AgreementLabel",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub label: Option<AgreementLabel>,

    /// The text or body of a package agreement.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "Agreement",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub text: Option<AgreementText>,

    /// The URL for a package agreement.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "AgreementUrl",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub url: Option<HttpUrl>,
}

impl Agreement {
    /// Returns `true` if all the `Agreement` fields are `None`.
    ///
    /// # Examples
    /// ```
    /// use winget_types::locale::Agreement;
    ///
    /// let mut agreement = Agreement::default();
    /// assert!(agreement.is_empty());
    ///
    /// agreement.label = Some("An agreement".parse()?);
    /// assert!(!agreement.is_empty());
    /// # Ok::<(), winget_types::LengthError>(())
    /// ```
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.label.is_none() && self.text.is_none() && self.url.is_none()
    }
}

use crate::BoundedString;

/// The Microsoft Entra ID resource used to download or install a package, with up to 512
/// characters.
pub type Resource = BoundedString<512>;

/// The Microsoft Entra ID scope used to download or install a package, with up to 512 characters.
pub type AuthenticationScope = BoundedString<512>;

/// The Microsoft Entra ID details used to download or install a package from a private
/// source.
#[derive(Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct MicrosoftEntraIdAuthenticationInfo {
    /// This field controls the resource which will be used when using Entra Id for downloading or
    /// installing packages.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub resource: Option<Resource>,

    /// This field controls the scope which will be used when using Entra Id for downloading or
    /// installing packages.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub scope: Option<AuthenticationScope>,
}

impl MicrosoftEntraIdAuthenticationInfo {
    /// Returns `true` if neither the resource nor the scope is set.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.resource.is_none() && self.scope.is_none()
    }
}

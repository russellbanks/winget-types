use super::DscV3Resources;

/// DSC v3 resources contained in a package.
#[derive(Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct DscV3 {
    /// The DSC v3 resources in the package.
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "DscV3Resources::is_empty", default)
    )]
    pub resources: DscV3Resources,
}

impl DscV3 {
    /// Returns `true` if the resources are empty.
    #[must_use]
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.resources.is_empty()
    }
}

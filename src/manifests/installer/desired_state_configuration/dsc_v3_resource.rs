use super::DscV3ResourceType;

/// A DSC v3 resource.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct DscV3Resource {
    /// The type of the resource, which is its full name.
    pub r#type: DscV3ResourceType,
}

impl DscV3Resource {
    /// Creates a new [`DscV3Resource`] from a type.
    #[must_use]
    pub const fn new(r#type: DscV3ResourceType) -> Self {
        Self { r#type }
    }
}

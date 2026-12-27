use super::DscV3ResourceType;
use crate::BoundedVec;

/// A list of up to 128 [`DscV3Resource`]s, the most that a manifest can have.
pub type DscV3Resources = BoundedVec<DscV3Resource, 128>;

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

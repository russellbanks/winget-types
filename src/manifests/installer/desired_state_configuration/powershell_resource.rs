use super::PowerShellResourceName;

/// A DSC resource in a PowerShell module.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct PowerShellResource {
    /// The name of the resource.
    pub name: PowerShellResourceName,
}

impl PowerShellResource {
    /// Creates a new [`PowerShellResource`] from a name.
    #[must_use]
    pub const fn new(name: PowerShellResourceName) -> Self {
        Self { name }
    }
}

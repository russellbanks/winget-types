use super::{PowerShellModuleName, PowerShellResources};
use crate::{BoundedSet, url::HttpUrl};

/// A set of up to 16 [`PowerShellModule`]s, the most that a manifest can have.
pub type PowerShellModules = BoundedSet<PowerShellModule, 16>;

/// A PowerShell module containing DSC resources.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct PowerShellModule {
    /// The URL of the PowerShell repository that has the module.
    pub repository_url: HttpUrl,
    /// The name of the module.
    pub module_name: PowerShellModuleName,
    /// The DSC resources in the module.
    pub resources: PowerShellResources,
}

impl PowerShellModule {
    /// Creates a new [`PowerShellModule`] from a repository URL, a module name, and an array of
    /// [`PowerShellResource`](super::PowerShellResource) or a [`PowerShellResources`].
    #[must_use]
    pub fn new<R: Into<PowerShellResources>>(
        repository_url: HttpUrl,
        module_name: PowerShellModuleName,
        resources: R,
    ) -> Self {
        Self {
            repository_url,
            module_name,
            resources: resources.into(),
        }
    }
}

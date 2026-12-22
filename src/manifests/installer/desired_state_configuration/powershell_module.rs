use alloc::string::String;

use super::PowerShellResource;
use crate::{BoundedVec, url::HttpUrl};

/// A PowerShell module containing DSC resources.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct PowerShellModule {
    /// The URL of the PowerShell repository that has the module.
    pub repository_url: HttpUrl,
    /// The name of the module.
    pub module_name: String,
    /// The DSC resources in the module.
    pub resources: BoundedVec<PowerShellResource, 64>,
}

impl PowerShellModule {
    /// Creates a new [PowerShellModule] from a repository URL, a module name, and an array or
    /// [`BoundedVec`] of [PowerShellResource].
    #[must_use]
    pub fn new<T: Into<String>, R: Into<BoundedVec<PowerShellResource, 64>>>(
        repository_url: HttpUrl,
        module_name: T,
        resources: R,
    ) -> Self {
        Self {
            repository_url,
            module_name: module_name.into(),
            resources: resources.into(),
        }
    }

    /// Returns the repository URL.
    #[must_use]
    #[inline]
    pub const fn repository_url(&self) -> &HttpUrl {
        &self.repository_url
    }

    /// Returns the module name as a string slice.
    #[must_use]
    #[inline]
    pub const fn module_name(&self) -> &str {
        self.module_name.as_str()
    }

    /// Returns the resources as a slice.
    #[must_use]
    #[inline]
    pub const fn resources(&self) -> &[PowerShellResource] {
        self.resources.as_slice()
    }
}

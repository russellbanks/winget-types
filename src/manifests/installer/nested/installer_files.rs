use super::portable_command_alias::PortableCommandAlias;
use crate::BoundedPath;

/// A file inside an archive that WinGet runs as the installer.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct NestedInstallerFiles {
    /// The path to the file, relative to the root of the archive.
    pub relative_file_path: BoundedPath<512>,

    /// The command alias used to run the file, if it's a portable package.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub portable_command_alias: Option<PortableCommandAlias>,
}

impl NestedInstallerFiles {
    /// Creates a `NestedInstallerFiles` for the file at `relative_file_path`, without a portable
    /// command alias.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::NestedInstallerFiles;
    ///
    /// let files = NestedInstallerFiles {
    ///     portable_command_alias: "app".parse().ok(),
    ///     ..NestedInstallerFiles::new(r"bin\app.exe".parse()?)
    /// };
    ///
    /// assert_eq!(files.relative_file_path.as_str(), r"bin\app.exe");
    /// # Ok::<(), winget_types::LengthError>(())
    /// ```
    #[must_use]
    pub const fn new(relative_file_path: BoundedPath<512>) -> Self {
        Self {
            relative_file_path,
            portable_command_alias: None,
        }
    }
}

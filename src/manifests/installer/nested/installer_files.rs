use super::portable_command_alias::PortableCommandAlias;
use crate::PathBuf;

/// A file inside an archive that WinGet runs as the installer.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct NestedInstallerFiles {
    /// The path to the file, relative to the root of the archive.
    pub relative_file_path: PathBuf,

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
    ///     ..NestedInstallerFiles::new(r"bin\app.exe")
    /// };
    ///
    /// assert_eq!(files.relative_file_path, r"bin\app.exe");
    /// ```
    #[must_use]
    pub fn new<P: Into<PathBuf>>(relative_file_path: P) -> Self {
        Self {
            relative_file_path: relative_file_path.into(),
            portable_command_alias: None,
        }
    }
}

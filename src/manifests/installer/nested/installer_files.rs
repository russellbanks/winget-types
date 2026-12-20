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

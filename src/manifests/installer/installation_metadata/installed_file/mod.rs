mod r#type;

use alloc::string::String;

pub use r#type::InstalledFileType;

use crate::{PathBuf, Sha256String};

/// A file that an installer installs, which WinGet can use to detect the installation.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct InstalledFile {
    /// The path to the installed file relative to the default install location.
    pub relative_file_path: PathBuf,

    /// The Sha256 hash of the installed file.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "FileSha256",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub sha256: Option<Sha256String>,

    /// The type of the installed file - [`launch`], [`uninstall`], or [`other`].
    /// If not specified, the file is treated as [`other`].
    ///
    /// [`launch`]: InstalledFileType::Launch
    /// [`uninstall`]: InstalledFileType::Uninstall
    /// [`other`]: InstalledFileType::Other
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "FileType",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub file_type: Option<InstalledFileType>,

    /// The parameter to use for invocable files.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub invocation_parameter: Option<String>,

    /// The display name to use for invocable files.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub display_name: Option<String>,
}

impl InstalledFile {
    /// Creates an `InstalledFile` for the file at `relative_file_path`, with no other values.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::{InstalledFile, InstalledFileType};
    ///
    /// let installed_file = InstalledFile {
    ///     file_type: Some(InstalledFileType::Launch),
    ///     ..InstalledFile::new(r"bin\app.exe")
    /// };
    ///
    /// assert_eq!(installed_file.relative_file_path, r"bin\app.exe");
    /// ```
    #[must_use]
    pub fn new<P: Into<PathBuf>>(relative_file_path: P) -> Self {
        Self {
            relative_file_path: relative_file_path.into(),
            sha256: None,
            file_type: None,
            invocation_parameter: None,
            display_name: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::InstalledFile;

    #[test]
    fn new_sets_only_the_path() {
        let installed_file = InstalledFile::new(r"path\to\file");

        assert_eq!(installed_file.relative_file_path, r"path\to\file");
        assert!(installed_file.sha256.is_none());
        assert!(installed_file.file_type.is_none());
        assert!(installed_file.invocation_parameter.is_none());
        assert!(installed_file.display_name.is_none());
    }
}

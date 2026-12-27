mod r#type;

pub use r#type::InstalledFileType;

use crate::{BoundedPath, BoundedSet, BoundedString, Sha256String};

/// The path to an installed file, relative to the default install location, with up to 2048
/// characters.
pub type InstalledFilePath = BoundedPath<2048>;

/// The parameter to run an installed file with, with up to 2048 characters.
pub type InvocationParameter = BoundedString<2048>;

/// The name to show for an installed file, with up to 256 characters.
pub type InstalledFileDisplayName = BoundedString<256>;

/// A set of up to 2048 [`InstalledFile`]s, the most that a manifest can have.
pub type InstalledFiles = BoundedSet<InstalledFile, 2048>;

/// A file that an installer installs, which WinGet can use to detect the installation.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct InstalledFile {
    /// The path to the installed file relative to the default install location.
    pub relative_file_path: InstalledFilePath,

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
    pub invocation_parameter: Option<InvocationParameter>,

    /// The display name to use for invocable files.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub display_name: Option<InstalledFileDisplayName>,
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
    ///     ..InstalledFile::new(r"bin\app.exe".parse()?)
    /// };
    ///
    /// assert_eq!(installed_file.relative_file_path.as_str(), r"bin\app.exe");
    /// # Ok::<(), winget_types::LengthError>(())
    /// ```
    #[must_use]
    pub const fn new(relative_file_path: InstalledFilePath) -> Self {
        Self {
            relative_file_path,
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
        let installed_file = InstalledFile::new(r"path\to\file".parse().unwrap());

        assert_eq!(installed_file.relative_file_path.as_str(), r"path\to\file");
        assert!(installed_file.sha256.is_none());
        assert!(installed_file.file_type.is_none());
        assert!(installed_file.invocation_parameter.is_none());
        assert!(installed_file.display_name.is_none());
    }
}

mod installed_file;

pub use installed_file::{InstalledFile, InstalledFileType};

use crate::{BoundedPath, BoundedSet};

/// Details of what an installer installs, which WinGet uses to detect the installation more
/// reliably.
///
/// # Examples
///
/// ```
/// use winget_types::{BoundedPath, installer::InstallationMetadata};
/// # use winget_types::LengthError;
///
/// let location = BoundedPath::<2048>::new(r"%ProgramFiles%\App")?;
/// let mut metadata = InstallationMetadata::new_install_location(location);
/// assert!(metadata.files.is_empty());
///
/// metadata.default_install_location = Some(BoundedPath::new(r"%LocalAppData%\App")?);
/// assert_eq!(
///     metadata.default_install_location.as_deref().map(|path| path.as_str()),
///     Some(r"%LocalAppData%\App")
/// );
/// # Ok::<(), LengthError>(())
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct InstallationMetadata {
    /// The default install location for the package.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub default_install_location: Option<BoundedPath<2048>>,

    /// The files installed for the package.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "BoundedSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub files: BoundedSet<InstalledFile, 2048>,
}

impl InstallationMetadata {
    /// Creates a new [`InstallationMetadata`] from a default install location
    /// and an array or [`BoundedSet`] of [`InstalledFile`].
    #[must_use]
    pub fn new<P, F>(default_install_location: P, files: F) -> Self
    where
        P: Into<Option<BoundedPath<2048>>>,
        F: Into<BoundedSet<InstalledFile, 2048>>,
    {
        Self {
            default_install_location: default_install_location.into(),
            files: files.into(),
        }
    }

    /// Creates a new [`InstallationMetadata`] from a default install location.
    #[must_use]
    pub fn new_install_location<P>(default_install_location: P) -> Self
    where
        P: Into<Option<BoundedPath<2048>>>,
    {
        Self {
            default_install_location: default_install_location.into(),
            files: BoundedSet::new(),
        }
    }

    /// Returns this installation metadata, with each value that isn't set taken from `fallback`.
    ///
    /// This is how an installer's installation metadata combines with the installation metadata at
    /// the root of a manifest, as the default install location and the installed files are each
    /// inherited on their own.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::{
    ///     BoundedPath,
    ///     installer::{InstallationMetadata, InstalledFile},
    /// };
    ///
    /// # use winget_types::LengthError;
    ///
    /// let program_files = BoundedPath::<2048>::new(r"%ProgramFiles%\App")?;
    /// let local_app_data = BoundedPath::<2048>::new(r"%LocalAppData%\App")?;
    /// let files = [InstalledFile::new("app.exe".parse()?)];
    /// let installer = InstallationMetadata::new_install_location(program_files.clone());
    /// let root = InstallationMetadata::new(local_app_data, files.clone());
    ///
    /// assert_eq!(
    ///     installer.or(root),
    ///     InstallationMetadata::new(program_files, files)
    /// );
    /// # Ok::<(), LengthError>(())
    /// ```
    #[must_use]
    pub fn or(self, fallback: Self) -> Self {
        Self {
            default_install_location: self
                .default_install_location
                .or(fallback.default_install_location),
            files: if self.files.is_empty() {
                fallback.files
            } else {
                self.files
            },
        }
    }

    /// Returns `true` if `default_install_location` is `None` and `files` is
    /// empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.default_install_location.is_none() && self.files.is_empty()
    }
}

pub use package::PackageDependency;

use crate::{BoundedSet, BoundedString};

mod package;

/// The name of a Windows feature, such as `NetFx3`, with up to 128 characters.
pub type WindowsFeature = BoundedString<128>;

/// A set of up to 16 [`WindowsFeature`]s, the most that a manifest can have.
pub type WindowsFeatures = BoundedSet<WindowsFeature, 16>;

/// The name of a Windows library, with up to 128 characters.
pub type WindowsLibrary = BoundedString<128>;

/// A set of up to 16 [`WindowsLibrary`]s, the most that a manifest can have.
pub type WindowsLibraries = BoundedSet<WindowsLibrary, 16>;

/// A set of up to 16 [`PackageDependency`]s, the most that a manifest can have.
pub type PackageDependencies = BoundedSet<PackageDependency, 16>;

/// The name of a dependency from outside the package's source, with up to 128 characters.
pub type ExternalDependency = BoundedString<128>;

/// A set of up to 16 [`ExternalDependency`]s, the most that a manifest can have.
pub type ExternalDependencies = BoundedSet<ExternalDependency, 16>;

/// Any dependencies required to install or run a package.
///
/// # Examples
///
/// ```
/// use winget_types::installer::Dependencies;
/// # use winget_types::{PackageIdentifier, PackageIdentifierError};
///
/// # fn main() -> Result<(), PackageIdentifierError> {
/// let dependencies = Dependencies {
///     packages: [PackageIdentifier::new("Microsoft.VCRedist.2015+.x64")?.into()].into(),
///     ..Dependencies::default()
/// };
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct Dependencies {
    /// List of Windows feature dependencies.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "WindowsFeatures::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub windows_features: WindowsFeatures,

    /// List of Windows library dependencies.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "WindowsLibraries::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub windows_libraries: WindowsLibraries,

    /// List of package dependencies from current source.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "PackageDependencies",
            skip_serializing_if = "PackageDependencies::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub packages: PackageDependencies,

    /// List of external package dependencies.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "ExternalDependencies",
            skip_serializing_if = "ExternalDependencies::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub external: ExternalDependencies,
}

impl Dependencies {
    /// Returns `true` if all the dependency fields are empty.
    ///
    /// # Examples
    /// ```
    /// # use winget_types::installer::{Dependencies, PackageDependency};
    /// # use winget_types::{PackageIdentifier, PackageIdentifierError};
    /// # fn main() -> Result<(), PackageIdentifierError> {
    /// let mut dependencies = Dependencies::default();
    ///
    /// assert!(dependencies.is_empty());
    ///
    /// let git = PackageIdentifier::new("Git.Git")?;
    /// dependencies.packages.insert(PackageDependency::new(git)).unwrap();
    ///
    /// assert!(!dependencies.is_empty());
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.windows_features.is_empty()
            && self.windows_libraries.is_empty()
            && self.packages.is_empty()
            && self.external.is_empty()
    }
}

#[cfg(all(feature = "serde", test))]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::Dependencies;
    use crate::PackageIdentifier;

    #[derive(Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Manifest {
        dependencies: Dependencies,
    }

    #[rstest]
    #[case(
        Manifest {
            dependencies: Dependencies {
                packages: [PackageIdentifier::new("Microsoft.VCRedist.2015+.x64").unwrap().into()]
                    .into(),
                ..Dependencies::default()
            },
        },
        indoc! {"
            Dependencies:
              PackageDependencies:
              - PackageIdentifier: Microsoft.VCRedist.2015+.x64
        "}
    )]
    fn serialize(#[case] manifest: Manifest, #[case] manifest_str: &str) {
        assert_eq!(
            serde_yaml::to_string(&manifest).as_deref().map_err(|_| ()),
            Ok(manifest_str)
        );
    }
}

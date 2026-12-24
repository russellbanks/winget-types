pub use package::PackageDependency;

use crate::{BoundedSet, BoundedString};

mod package;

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
            skip_serializing_if = "BoundedSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub windows_features: BoundedSet<BoundedString<128>, 16>,

    /// List of Windows library dependencies.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "BoundedSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub windows_libraries: BoundedSet<BoundedString<128>, 16>,

    /// List of package dependencies from current source.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "PackageDependencies",
            skip_serializing_if = "BoundedSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub packages: BoundedSet<PackageDependency, 16>,

    /// List of external package dependencies.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "ExternalDependencies",
            skip_serializing_if = "BoundedSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub external: BoundedSet<BoundedString<128>, 16>,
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

use crate::{ManifestType, ManifestVersion, PackageIdentifier, PackageVersion};

/// The values that every kind of manifest has.
///
/// Implemented by [`InstallerManifest`], [`DefaultLocaleManifest`], [`LocaleManifest`] and
/// [`VersionManifest`].
///
/// This trait is sealed, so it can't be implemented outside this crate.
///
/// [`InstallerManifest`]: crate::installer::InstallerManifest
/// [`DefaultLocaleManifest`]: crate::locale::DefaultLocaleManifest
/// [`LocaleManifest`]: crate::locale::LocaleManifest
/// [`VersionManifest`]: crate::VersionManifest
pub trait Manifest: private::Sealed {
    /// The URL of the JSON schema for this kind of manifest.
    const SCHEMA: &'static str;

    /// The value of the `ManifestType` field for this kind of manifest.
    const TYPE: ManifestType;

    /// Returns the package identifier.
    fn package_identifier(&self) -> &PackageIdentifier;

    /// Returns the package version.
    fn package_version(&self) -> &PackageVersion;

    /// Returns the manifest version.
    fn manifest_version(&self) -> ManifestVersion;

    /// Updates the manifest version to the [latest](ManifestVersion::DEFAULT).
    fn update_manifest_version(&mut self);
}

/// Seals [`Manifest`], as other crates can't name a trait in a private module.
///
/// ```compile_fail,E0277
/// use winget_types::{
///     Manifest, ManifestType, ManifestVersion, PackageIdentifier, PackageVersion,
/// };
///
/// struct OtherManifest;
///
/// impl Manifest for OtherManifest {
///     const SCHEMA: &'static str = "";
///     const TYPE: ManifestType = ManifestType::Version;
///
///     fn package_identifier(&self) -> &PackageIdentifier {
///         todo!()
///     }
///
///     fn package_version(&self) -> &PackageVersion {
///         todo!()
///     }
///
///     fn manifest_version(&self) -> ManifestVersion {
///         todo!()
///     }
///
///     fn update_manifest_version(&mut self) {}
/// }
/// ```
mod private {
    use crate::{DefaultLocaleManifest, InstallerManifest, LocaleManifest, VersionManifest};

    pub trait Sealed {}

    impl Sealed for InstallerManifest {}
    impl Sealed for DefaultLocaleManifest {}
    impl Sealed for LocaleManifest {}
    impl Sealed for VersionManifest {}
}

use crate::{ManifestType, ManifestVersion, PackageIdentifier, PackageVersion};

/// The values that every kind of manifest has.
///
/// Implemented by [`InstallerManifest`], [`DefaultLocaleManifest`], [`LocaleManifest`] and
/// [`VersionManifest`].
///
/// [`InstallerManifest`]: crate::installer::InstallerManifest
/// [`DefaultLocaleManifest`]: crate::locale::DefaultLocaleManifest
/// [`LocaleManifest`]: crate::locale::LocaleManifest
/// [`VersionManifest`]: crate::VersionManifest
pub trait Manifest {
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

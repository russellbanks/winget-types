//! Types for the manifests of the [Windows Package Manager] (WinGet).
//!
//! A version of a package is described by several manifests, and this crate has a type for each:
//!
//! - [`InstallerManifest`] describes how to install the package.
//! - [`DefaultLocaleManifest`] has the package's metadata, such as its name, publisher and
//!   license, in its default locale.
//! - [`LocaleManifest`] has the metadata in another locale.
//! - [`VersionManifest`] names the package version and its default locale.
//!
//! The types follow version [`1.28.0`](ManifestVersion::DEFAULT) of the manifest schema. A value
//! with a rule in the schema has its own type, such as [`PackageIdentifier`] or
//! [`Publisher`](locale::Publisher), which checks the rule when it's created. A value that's read
//! in is valid as soon as it's parsed, so it doesn't need checking again.
//!
//! # Reading a manifest
//!
//! Reading and writing manifests needs the `serde` feature, which is off by default. With it,
//! every manifest can be read from and written to YAML with any serde YAML crate. This example
//! uses [`yaml_serde`].
//!
//! ```toml
//! [dependencies]
//! winget-types = { version = "0.7", features = ["serde"] }
//! ```
//!
//! ```
//! # #[cfg(feature = "serde")]
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # use serde_yaml as yaml_serde;
//! use winget_types::installer::{Architecture, InstallerManifest, InstallerType};
//!
//! let yaml = "
//! PackageIdentifier: Contoso.App
//! PackageVersion: 1.2.3
//! InstallerType: msi
//! Installers:
//!   - Architecture: x64
//!     InstallerUrl: https://example.com/app-x64.msi
//!     InstallerSha256: DC0B8107F389781CE874597D4AD6470BEDD554C7F29A484C776A391591C374BD
//! ManifestType: installer
//! ManifestVersion: 1.28.0
//! ";
//!
//! let manifest: InstallerManifest = yaml_serde::from_str(yaml)?;
//!
//! assert_eq!(manifest.package_identifier.as_str(), "Contoso.App");
//! assert_eq!(manifest.r#type, Some(InstallerType::Msi));
//! assert_eq!(manifest.installers[0].architecture, Architecture::X64);
//! # Ok(())
//! # }
//! # #[cfg(not(feature = "serde"))]
//! # fn main() {}
//! ```
//!
//! To read a manifest whose type isn't known in advance, read it as a
//! [`GenericManifest`](utils::GenericManifest) first, then as the type its
//! [`ManifestType`] names.
//!
//! # Creating values
//!
//! Each validated type has a `new` function and a [`FromStr`](core::str::FromStr)
//! implementation, which return an error that explains which rule a value breaks.
//!
//! ```
//! use winget_types::{PackageIdentifier, PackageIdentifierError};
//!
//! let identifier = "Contoso.App".parse::<PackageIdentifier>()?;
//! assert_eq!(identifier.as_str(), "Contoso.App");
//!
//! // A package identifier needs at least two parts
//! assert!("Contoso".parse::<PackageIdentifier>().is_err());
//! # Ok::<(), PackageIdentifierError>(())
//! ```
//!
//! # Features
//!
//! - `std` (default) uses the standard library. Without it, the crate is `no_std` and needs only
//!   `alloc`.
//! - `serde` implements `Serialize` and `Deserialize` for the manifests and their
//!   values.
//! - `chrono`, `jiff` and `time` convert a [`ReleaseDate`](installer::ReleaseDate) to and from
//!   the date type of the crate with the same name.
//!
//! [Windows Package Manager]: https://learn.microsoft.com/windows/package-manager/
//! [`yaml_serde`]: https://crates.io/crates/yaml_serde

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;
extern crate core;
mod bounded;
mod manifest;
mod manifest_type;
mod manifest_version;
mod manifests;
mod package_identifier;
mod package_version;
/// URL types for the URL fields of a manifest.
pub mod url;
/// Supporting types and constants used by the manifests.
pub mod utils;
/// A package version that compares the way WinGet compares versions.
pub mod version;

pub use bounded::{
    BoundedPath, BoundedSet, BoundedString, BoundedVec, LengthError, TooManyItemsError,
};
pub use compact_str;
pub use enumset;
pub use heapless;
pub use icu_locale;
pub use manifest::Manifest;
pub use manifest_type::{ManifestType, ManifestTypeOf, ManifestTypeWithLocale};
pub use manifest_version::{ManifestVersion, ManifestVersionError};
pub use manifests::*;
pub use package_family_name;
pub use package_identifier::{PackageIdentifier, PackageIdentifierError};
pub use package_version::{PackageVersion, PackageVersionError};
pub use sha2;
pub use typed_path;
pub use utils::{
    language_tag::{LanguageTag, LanguageTagError},
    sha256::{Sha256String, Sha256StringError},
};
pub use version::Version;

/// An owned Windows path.
///
/// WinGet paths are always Windows paths, so this parses them with Windows rules regardless of
/// the platform this crate is compiled for.
pub type PathBuf = typed_path::Utf8WindowsPathBuf;

/// A borrowed Windows path.
///
/// WinGet paths are always Windows paths, so this parses them with Windows rules regardless of
/// the platform this crate is compiled for.
pub type Path = typed_path::Utf8WindowsPath;

/// Characters that a package identifier, package version or file extension can't contain.
///
/// These are the characters that Windows doesn't allow in a file name.
pub const DISALLOWED_CHARACTERS: [char; 9] = ['\\', '/', ':', '*', '?', '\"', '<', '>', '|'];

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use rstest::rstest;
    use typed_path::Utf8WindowsComponent;

    use super::{Path, PathBuf};

    #[rstest]
    #[case(r"%ProgramFiles%\App\app.exe")]
    #[case("%ProgramFiles%/App/app.exe")]
    fn splits_on_windows_separators(#[case] path: &str) {
        let path = Path::new(path);

        assert_eq!(
            path.components().collect::<Vec<_>>(),
            [
                Utf8WindowsComponent::Normal("%ProgramFiles%"),
                Utf8WindowsComponent::Normal("App"),
                Utf8WindowsComponent::Normal("app.exe"),
            ]
        );
        assert_eq!(path.file_name(), Some("app.exe"));
    }

    #[test]
    fn drive_path_is_absolute() {
        assert!(Path::new(r"C:\Program Files\App").is_absolute());
    }

    #[test]
    fn joins_with_backslash() {
        assert_eq!(
            PathBuf::from("%LocalAppData%").join("App").as_str(),
            r"%LocalAppData%\App"
        );
    }
}

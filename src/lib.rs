#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;
extern crate core;
mod manifest;
mod manifest_type;
mod manifest_version;
mod manifests;
mod package_identifier;
mod package_version;
pub mod url;
pub mod utils;
pub mod version;

pub use compact_str;
pub use enumset;
pub use heapless;
pub use icu_locale;
pub use manifest::Manifest;
pub use manifest_type::{ManifestType, ManifestTypeWithLocale};
pub use manifest_version::{ManifestVersion, ManifestVersionError};
pub use manifests::*;
pub use package_family_name;
pub use package_identifier::{PackageIdentifier, PackageIdentifierError};
pub use package_version::{PackageVersion, PackageVersionError};
pub use sha2;
pub use typed_path;
pub use utils::{
    language_tag::LanguageTag,
    sha_256::{Sha256String, Sha256StringError},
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

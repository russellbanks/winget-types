//! Round-trip tests for complete manifests.
//!
//! Each fixture is written in the order and format that the crate serializes to, so
//! deserializing and serializing it again must give back the exact same text. Comparing text
//! (rather than values) also catches fields that are silently dropped because of a wrong name.

#![cfg(feature = "serde")]

use rstest::rstest;
use serde::{Serialize, de::DeserializeOwned};
use winget_types::{
    DefaultLocaleManifest, InstallerManifest, LocaleManifest, Manifest, ManifestVersion,
    VersionManifest, installer::Scope,
};

const VERSION: &str = include_str!("fixtures/version.yaml");
const DEFAULT_LOCALE: &str = include_str!("fixtures/default_locale.yaml");
const LOCALE: &str = include_str!("fixtures/locale.yaml");
const INSTALLER_MULTI: &str = include_str!("fixtures/installer_multi.yaml");
const INSTALLER_ZIP_PORTABLE: &str = include_str!("fixtures/installer_zip_portable.yaml");
const INSTALLER_MSIX: &str = include_str!("fixtures/installer_msix.yaml");

/// Deserializes a fixture, checks it serializes back to the same text, and returns it.
///
/// The fixture is also read through [`serde_yaml::from_reader`], which can't lend out strings
/// borrowed from its input, to check that no type requires a borrowed string.
fn round_trip<T: Serialize + DeserializeOwned>(fixture: &str) -> T {
    // Fixtures may be checked out with CRLF line endings on Windows
    let fixture = fixture.replace("\r\n", "\n");

    let from_reader = serde_yaml::from_reader::<_, T>(fixture.as_bytes()).unwrap();
    assert_eq!(
        serde_yaml::to_string(&from_reader).unwrap(),
        fixture,
        "manifest read from a reader differs from fixture"
    );

    let manifest = serde_yaml::from_str::<T>(&fixture).unwrap();
    let serialized = serde_yaml::to_string(&manifest).unwrap();

    assert_eq!(
        serialized, fixture,
        "serialized manifest differs from fixture"
    );

    manifest
}

#[test]
fn version_manifest() {
    let manifest = round_trip::<VersionManifest>(VERSION);

    assert_eq!(manifest.package_identifier().as_str(), "Contoso.App");
    assert_eq!(manifest.default_locale.to_string(), "en-US");
    assert_eq!(manifest.manifest_version, ManifestVersion::DEFAULT);
}

#[test]
fn version_manifest_default_locale_can_be_changed() {
    let mut manifest = round_trip::<VersionManifest>(VERSION);

    manifest.default_locale = "de-DE".parse().unwrap();

    assert_eq!(
        serde_yaml::to_string(&manifest).unwrap(),
        VERSION
            .replace("\r\n", "\n")
            .replace("DefaultLocale: en-US", "DefaultLocale: de-DE")
    );
}

#[test]
fn default_locale_manifest() {
    let manifest = round_trip::<DefaultLocaleManifest>(DEFAULT_LOCALE);

    assert_eq!(manifest.tags.len(), 2);
    assert!(manifest.description.is_some());
}

#[test]
fn locale_manifest() {
    let manifest = round_trip::<LocaleManifest>(LOCALE);

    assert_eq!(manifest.package_locale.to_string(), "de-DE");
}

/// WinGet shows these lists in the order they're written, so the order must survive being read and
/// written again. No list here is in alphabetical order.
#[rstest]
#[case::agreements(
    "Agreements:\n- AgreementLabel: Terms of Service\n- AgreementLabel: Privacy Policy\n"
)]
#[case::documentations(
    "Documentations:\n- DocumentLabel: Quick Start\n- DocumentLabel: Advanced Guide\n"
)]
#[case::icons(
    "Icons:\n- IconUrl: https://example.com/light.png\n  IconFileType: png\n- IconUrl: https://example.com/dark.png\n  IconFileType: png\n"
)]
fn locale_lists_keep_their_order(#[case] list: &str) {
    let yaml = |manifest_type| {
        format!(
            "PackageIdentifier: Contoso.App\nPackageVersion: 1.2.3\nPackageLocale: en-US\nPublisher: \
             Contoso\nPackageName: Contoso App\nLicense: MIT\nShortDescription: An app by \
             Contoso\n{list}ManifestType: {manifest_type}\nManifestVersion: 1.28.0\n"
        )
    };

    round_trip::<DefaultLocaleManifest>(&yaml("defaultLocale"));
    round_trip::<LocaleManifest>(&yaml("locale"));
}

#[test]
fn multi_installer_manifest() {
    let manifest = round_trip::<InstallerManifest>(INSTALLER_MULTI);

    assert_eq!(manifest.installers.len(), 2);
    assert_eq!(manifest.return_codes.expected_return_codes().len(), 2);
    assert_eq!(
        manifest
            .installers
            .iter()
            .map(|installer| installer.scope(&manifest))
            .collect::<Vec<_>>(),
        [Some(Scope::User), Some(Scope::Machine)]
    );
}

#[test]
fn zip_portable_installer_manifest() {
    let manifest = round_trip::<InstallerManifest>(INSTALLER_ZIP_PORTABLE);

    assert_eq!(manifest.dependencies.packages.len(), 1);
    assert_eq!(manifest.archive_binaries_depend_on_path, Some(true));
    assert!(
        manifest
            .installers
            .iter()
            .all(|installer| installer.nested_installer_files.len() == 1)
    );
}

#[test]
fn msix_installer_manifest() {
    let manifest = round_trip::<InstallerManifest>(INSTALLER_MSIX);

    assert!(manifest.package_family_name.is_some());
    assert!(manifest.markets.is_some());
    assert!(!manifest.unsupported_arguments.is_empty());
    assert!(manifest.installers[0].signature_sha256.is_some());
}

#[test]
fn optimize_preserves_already_optimized_manifests() {
    for fixture in [INSTALLER_MULTI, INSTALLER_ZIP_PORTABLE, INSTALLER_MSIX] {
        let original = serde_yaml::from_str::<InstallerManifest>(fixture).unwrap();

        let mut optimized = original.clone();
        optimized.optimize();

        assert_eq!(optimized, original);
    }
}

#[test]
fn schema_urls_match_manifest_version() {
    let version = ManifestVersion::DEFAULT.to_string();

    for schema in [
        InstallerManifest::SCHEMA,
        DefaultLocaleManifest::SCHEMA,
        LocaleManifest::SCHEMA,
        VersionManifest::SCHEMA,
    ] {
        assert!(
            schema.ends_with(&format!(".{version}.schema.json")),
            "{schema} does not match manifest version {version}"
        );
    }
}

#[test]
fn duplicate_return_codes_are_rejected() {
    let fixture = INSTALLER_MULTI.replace("\r\n", "\n");

    // A root success code that is also a root expected return code
    let root = fixture.replace(
        "InstallerSuccessCodes:\n- 3010",
        "InstallerSuccessCodes:\n- 1618",
    );

    // An installer's own success code that is also its own expected return code
    let installer = fixture.replace(
        "  Scope: user\n",
        "  Scope: user\n  InstallerSuccessCodes:\n  - 5\n  ExpectedReturnCodes:\n  - InstallerReturnCode: 5\n    ReturnResponse: custom\n",
    );

    for manifest in [root, installer] {
        let error = serde_yaml::from_str::<InstallerManifest>(&manifest).unwrap_err();
        assert!(
            error.to_string().contains("appears more than once"),
            "{error}"
        );
    }
}

#[test]
fn misfiled_restricted_capabilities_are_kept_until_optimized() {
    let fixture = INSTALLER_MSIX.replace("\r\n", "\n");
    let misfiled = fixture.replace("RestrictedCapabilities:\n", "");
    assert_ne!(misfiled, fixture);

    let mut manifest = serde_yaml::from_str::<InstallerManifest>(&misfiled).unwrap();
    assert_eq!(serde_yaml::to_string(&manifest).unwrap(), misfiled);

    manifest.optimize();
    assert_eq!(serde_yaml::to_string(&manifest).unwrap(), fixture);
}

#[test]
fn misfiled_unrestricted_capabilities_are_kept_until_optimized() {
    let fixture = INSTALLER_MSIX.replace("\r\n", "\n");
    let misfiled = fixture.replace(
        "Capabilities:\n- internetClient\nRestrictedCapabilities:\n- runFullTrust\n",
        "RestrictedCapabilities:\n- runFullTrust\n- internetClient\n",
    );
    assert_ne!(misfiled, fixture);

    let mut manifest = serde_yaml::from_str::<InstallerManifest>(&misfiled).unwrap();
    assert_eq!(serde_yaml::to_string(&manifest).unwrap(), misfiled);

    manifest.optimize();
    assert_eq!(serde_yaml::to_string(&manifest).unwrap(), fixture);
}

#[test]
fn misfiled_unrestricted_capabilities_are_inherited_with_the_restricted_list() {
    use winget_types::{
        enumset::EnumSet,
        installer::{Capabilities, Capability, Installer, RestrictedCapability},
    };

    let fixture = INSTALLER_MSIX.replace("\r\n", "\n");
    let yaml = fixture.replace(
        "Capabilities:\n- internetClient\nRestrictedCapabilities:\n- runFullTrust\n",
        "RestrictedCapabilities:\n- internetClient\n",
    );
    assert_ne!(yaml, fixture);

    let mut manifest = serde_yaml::from_str::<InstallerManifest>(&yaml).unwrap();
    let inherits = manifest.installers[0].clone();
    let overrides = Installer {
        capabilities: Capabilities::new(
            EnumSet::empty(),
            RestrictedCapability::PackageManagement.into(),
        ),
        ..inherits.clone()
    };
    manifest.installers = [inherits, overrides].into();

    manifest.flatten();

    assert!(manifest.capabilities.is_empty());
    assert_eq!(
        manifest.installers[0].capabilities,
        Capabilities::new(Capability::InternetClient.into(), EnumSet::empty())
    );
    assert_eq!(
        manifest.installers[1].capabilities,
        Capabilities::new(
            EnumSet::empty(),
            RestrictedCapability::PackageManagement.into()
        )
    );
}

//! Tests for fields that the WinGet schemas allow to be `null`.
//!
//! The schemas type these fields as, for example, `["array", "null"]`, so a manifest may give
//! `null` in place of a value. A `null` field must deserialize the same as leaving it out.
//!
//! WinGet also reads an empty value as `null`, even when it's quoted, so an optional string field
//! written as `""` must deserialize the same as leaving it out too.

#![cfg(feature = "serde")]

use rstest::rstest;
use winget_types::{DefaultLocaleManifest, InstallerManifest, LocaleManifest};

const SHA_256: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Deserializes an installer manifest with `root` added at the root and `installer` added to its
/// only installer.
fn installer_manifest(root: &str, installer: &str) -> InstallerManifest {
    let yaml = format!(
        "PackageIdentifier: Contoso.App\n\
         PackageVersion: 1.0.0\n\
         {root}\
         Installers:\n\
         - Architecture: x64\n  \
           InstallerUrl: https://example.com/app.exe\n  \
           InstallerSha256: {SHA_256}\n\
         {installer}\
         ManifestType: installer\n\
         ManifestVersion: 1.10.0\n"
    );

    serde_yaml::from_str(&yaml).unwrap_or_else(|error| panic!("{error}\n\n{yaml}"))
}

/// Deserializes a default locale manifest with `fields` added, and serializes it again.
///
/// Locale manifests don't implement `PartialEq`, so tests compare them as serialized text.
fn default_locale_manifest(fields: &str) -> String {
    let yaml = format!(
        "PackageIdentifier: Contoso.App\n\
         PackageVersion: 1.0.0\n\
         PackageLocale: en-US\n\
         Publisher: Contoso\n\
         PackageName: App\n\
         License: MIT\n\
         ShortDescription: An app\n\
         {fields}\
         ManifestType: defaultLocale\n\
         ManifestVersion: 1.10.0\n"
    );

    let manifest = serde_yaml::from_str::<DefaultLocaleManifest>(&yaml)
        .unwrap_or_else(|error| panic!("{error}\n\n{yaml}"));
    serde_yaml::to_string(&manifest).unwrap()
}

/// Deserializes a locale manifest with `fields` added, and serializes it again.
fn locale_manifest(fields: &str) -> String {
    let yaml = format!(
        "PackageIdentifier: Contoso.App\n\
         PackageVersion: 1.0.0\n\
         PackageLocale: fr-FR\n\
         {fields}\
         ManifestType: locale\n\
         ManifestVersion: 1.10.0\n"
    );

    let manifest = serde_yaml::from_str::<LocaleManifest>(&yaml)
        .unwrap_or_else(|error| panic!("{error}\n\n{yaml}"));
    serde_yaml::to_string(&manifest).unwrap()
}

#[rstest]
fn null_installer_field(
    #[values(
        "InstallerLocale",
        "Platform",
        "MinimumOSVersion",
        "InstallerType",
        "NestedInstallerType",
        "NestedInstallerFiles",
        "Scope",
        "InstallModes",
        "InstallerSuccessCodes",
        "ExpectedReturnCodes",
        "UpgradeBehavior",
        "Commands",
        "Protocols",
        "FileExtensions",
        "Dependencies",
        "PackageFamilyName",
        "ProductCode",
        "Capabilities",
        "RestrictedCapabilities",
        "Markets",
        "InstallerAbortsTerminal",
        "ReleaseDate",
        "InstallLocationRequired",
        "RequireExplicitUpgrade",
        "DisplayInstallWarnings",
        "UnsupportedOSArchitectures",
        "UnsupportedArguments",
        "AppsAndFeaturesEntries",
        "ElevationRequirement",
        "DownloadCommandProhibited",
        "RepairBehavior",
        "ArchiveBinariesDependOnPath",
        "Authentication",
        "DesiredStateConfiguration"
    )]
    field: &str,
) {
    let omitted = installer_manifest("", "");

    assert_eq!(
        installer_manifest(&format!("{field}: ~\n"), ""),
        omitted,
        "null at the root"
    );
    assert_eq!(
        installer_manifest("", &format!("  {field}: ~\n")),
        omitted,
        "null in an installer"
    );
}

#[test]
fn null_channel() {
    assert_eq!(
        installer_manifest("Channel: ~\n", ""),
        installer_manifest("", "")
    );
}

#[test]
fn null_signature_sha256() {
    assert_eq!(
        installer_manifest("", "  SignatureSha256: ~\n"),
        installer_manifest("", "")
    );
}

/// Each case gives an installer's fields with a nested `null`, and the same fields with that value
/// left out.
#[rstest]
#[case("  Dependencies:\n    WindowsFeatures: ~\n", "  Dependencies: {}\n")]
#[case("  Dependencies:\n    WindowsLibraries: ~\n", "  Dependencies: {}\n")]
#[case(
    "  Dependencies:\n    PackageDependencies: ~\n",
    "  Dependencies: {}\n"
)]
#[case(
    "  Dependencies:\n    ExternalDependencies: ~\n",
    "  Dependencies: {}\n"
)]
#[case(
    "  NestedInstallerFiles:\n  - RelativeFilePath: app.exe\n    PortableCommandAlias: ~\n",
    "  NestedInstallerFiles:\n  - RelativeFilePath: app.exe\n"
)]
#[case(
    "  ExpectedReturnCodes:\n  - InstallerReturnCode: 1\n    ReturnResponse: packageInUse\n    ReturnResponseUrl: ~\n",
    "  ExpectedReturnCodes:\n  - InstallerReturnCode: 1\n    ReturnResponse: packageInUse\n"
)]
#[case(
    "  Markets:\n    AllowedMarkets: ~\n",
    "  Markets:\n    AllowedMarkets: []\n"
)]
#[case(
    "  Markets:\n    ExcludedMarkets: ~\n",
    "  Markets:\n    ExcludedMarkets: []\n"
)]
#[case(
    "  Authentication:\n    AuthenticationType: microsoftEntraId\n    MicrosoftEntraIdAuthenticationInfo: ~\n",
    "  Authentication:\n    AuthenticationType: microsoftEntraId\n"
)]
#[case(
    "  Authentication:\n    AuthenticationType: microsoftEntraId\n    MicrosoftEntraIdAuthenticationInfo:\n      Resource: ~\n      Scope: scope\n",
    "  Authentication:\n    AuthenticationType: microsoftEntraId\n    MicrosoftEntraIdAuthenticationInfo:\n      Scope: scope\n"
)]
#[case(
    "  Authentication:\n    AuthenticationType: microsoftEntraId\n    MicrosoftEntraIdAuthenticationInfo:\n      Resource: resource\n      Scope: ~\n",
    "  Authentication:\n    AuthenticationType: microsoftEntraId\n    MicrosoftEntraIdAuthenticationInfo:\n      Resource: resource\n"
)]
#[case(
    "  InstallationMetadata:\n    DefaultInstallLocation: ~\n",
    "  InstallationMetadata: {}\n"
)]
#[case(
    "  InstallationMetadata:\n    Files: ~\n",
    "  InstallationMetadata: {}\n"
)]
#[case(
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n      FileSha256: ~\n",
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n"
)]
#[case(
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n      FileType: ~\n",
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n"
)]
#[case(
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n      InvocationParameter: ~\n",
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n"
)]
#[case(
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n      DisplayName: ~\n",
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: ~\n    Publisher: Contoso\n",
    "  AppsAndFeaturesEntries:\n  - Publisher: Contoso\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n    Publisher: ~\n",
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n    DisplayVersion: ~\n",
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n    ProductCode: ~\n",
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n    UpgradeCode: ~\n",
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n    InstallerType: ~\n",
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n"
)]
#[case(
    "  DesiredStateConfiguration:\n    PowerShell: ~\n",
    "  DesiredStateConfiguration: {}\n"
)]
#[case(
    "  DesiredStateConfiguration:\n    DSCv3: ~\n",
    "  DesiredStateConfiguration: {}\n"
)]
#[case("  InstallerSwitches:\n    Silent: ~\n", "  InstallerSwitches: {}\n")]
#[case(
    "  InstallerSwitches:\n    SilentWithProgress: ~\n",
    "  InstallerSwitches: {}\n"
)]
#[case(
    "  InstallerSwitches:\n    Interactive: ~\n",
    "  InstallerSwitches: {}\n"
)]
#[case(
    "  InstallerSwitches:\n    InstallLocation: ~\n",
    "  InstallerSwitches: {}\n"
)]
#[case("  InstallerSwitches:\n    Log: ~\n", "  InstallerSwitches: {}\n")]
#[case("  InstallerSwitches:\n    Upgrade: ~\n", "  InstallerSwitches: {}\n")]
#[case("  InstallerSwitches:\n    Custom: ~\n", "  InstallerSwitches: {}\n")]
#[case("  InstallerSwitches:\n    Repair: ~\n", "  InstallerSwitches: {}\n")]
fn null_nested_installer_field(#[case] with_null: &str, #[case] omitted: &str) {
    assert_eq!(
        installer_manifest("", with_null),
        installer_manifest("", omitted)
    );
}

#[rstest]
fn null_default_locale_field(
    #[values(
        "PublisherUrl",
        "PublisherSupportUrl",
        "PrivacyUrl",
        "Author",
        "PackageUrl",
        "LicenseUrl",
        "Copyright",
        "CopyrightUrl",
        "Description",
        "Moniker",
        "Tags",
        "Agreements",
        "ReleaseNotes",
        "ReleaseNotesUrl",
        "PurchaseUrl",
        "InstallationNotes",
        "Documentations",
        "Icons"
    )]
    field: &str,
) {
    assert_eq!(
        default_locale_manifest(&format!("{field}: ~\n")),
        default_locale_manifest("")
    );
}

#[rstest]
fn null_locale_field(
    #[values(
        "Publisher",
        "PublisherUrl",
        "PublisherSupportUrl",
        "PrivacyUrl",
        "Author",
        "PackageName",
        "PackageUrl",
        "License",
        "LicenseUrl",
        "Copyright",
        "CopyrightUrl",
        "ShortDescription",
        "Description",
        "Tags",
        "Agreements",
        "ReleaseNotes",
        "ReleaseNotesUrl",
        "PurchaseUrl",
        "InstallationNotes",
        "Documentations",
        "Icons"
    )]
    field: &str,
) {
    assert_eq!(
        locale_manifest(&format!("{field}: ~\n")),
        locale_manifest("")
    );
}

/// Each case gives a locale's fields with a nested `null`, and the same fields with that value
/// left out.
#[rstest]
#[case(
    "Agreements:\n- AgreementLabel: ~\n  Agreement: Terms\n",
    "Agreements:\n- Agreement: Terms\n"
)]
#[case(
    "Agreements:\n- AgreementLabel: Label\n  Agreement: ~\n",
    "Agreements:\n- AgreementLabel: Label\n"
)]
#[case(
    "Agreements:\n- AgreementLabel: Label\n  AgreementUrl: ~\n",
    "Agreements:\n- AgreementLabel: Label\n"
)]
#[case(
    "Documentations:\n- DocumentLabel: ~\n  DocumentUrl: https://example.com\n",
    "Documentations:\n- DocumentUrl: https://example.com\n"
)]
#[case(
    "Documentations:\n- DocumentLabel: Docs\n  DocumentUrl: ~\n",
    "Documentations:\n- DocumentLabel: Docs\n"
)]
#[case(
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n  IconResolution: ~\n",
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n"
)]
#[case(
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n  IconTheme: ~\n",
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n"
)]
#[case(
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n  IconSha256: ~\n",
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n"
)]
fn null_nested_locale_field(#[case] with_null: &str, #[case] omitted: &str) {
    assert_eq!(
        default_locale_manifest(with_null),
        default_locale_manifest(omitted)
    );
    assert_eq!(locale_manifest(with_null), locale_manifest(omitted));
}

#[rstest]
fn empty_installer_field(
    #[values(
        "InstallerLocale",
        "MinimumOSVersion",
        "InstallerType",
        "NestedInstallerType",
        "Scope",
        "UpgradeBehavior",
        "PackageFamilyName",
        "ProductCode",
        "ReleaseDate",
        "ElevationRequirement",
        "RepairBehavior"
    )]
    field: &str,
    #[values("\"\"", "''")] empty: &str,
) {
    let omitted = installer_manifest("", "");

    assert_eq!(
        installer_manifest(&format!("{field}: {empty}\n"), ""),
        omitted,
        "empty at the root"
    );
    assert_eq!(
        installer_manifest("", &format!("  {field}: {empty}\n")),
        omitted,
        "empty in an installer"
    );
}

#[test]
fn empty_channel() {
    assert_eq!(
        installer_manifest("Channel: \"\"\n", ""),
        installer_manifest("", "")
    );
}

/// Each case gives an installer's fields with a nested `""`, and the same fields with that value
/// left out.
#[rstest]
#[case("  SignatureSha256: \"\"\n", "")]
#[case(
    "  NestedInstallerFiles:\n  - RelativeFilePath: app.exe\n    PortableCommandAlias: \"\"\n",
    "  NestedInstallerFiles:\n  - RelativeFilePath: app.exe\n"
)]
#[case(
    "  Dependencies:\n    PackageDependencies:\n    - PackageIdentifier: Contoso.Runtime\n      MinimumVersion: \"\"\n",
    "  Dependencies:\n    PackageDependencies:\n    - PackageIdentifier: Contoso.Runtime\n"
)]
#[case(
    "  ExpectedReturnCodes:\n  - InstallerReturnCode: 1\n    ReturnResponse: packageInUse\n    ReturnResponseUrl: \"\"\n",
    "  ExpectedReturnCodes:\n  - InstallerReturnCode: 1\n    ReturnResponse: packageInUse\n"
)]
#[case(
    "  Authentication:\n    AuthenticationType: microsoftEntraId\n    MicrosoftEntraIdAuthenticationInfo:\n      Resource: \"\"\n      Scope: scope\n",
    "  Authentication:\n    AuthenticationType: microsoftEntraId\n    MicrosoftEntraIdAuthenticationInfo:\n      Scope: scope\n"
)]
#[case(
    "  Authentication:\n    AuthenticationType: microsoftEntraId\n    MicrosoftEntraIdAuthenticationInfo:\n      Resource: resource\n      Scope: \"\"\n",
    "  Authentication:\n    AuthenticationType: microsoftEntraId\n    MicrosoftEntraIdAuthenticationInfo:\n      Resource: resource\n"
)]
#[case(
    "  InstallationMetadata:\n    DefaultInstallLocation: \"\"\n",
    "  InstallationMetadata: {}\n"
)]
#[case(
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n      FileSha256: \"\"\n",
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n"
)]
#[case(
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n      FileType: \"\"\n",
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n"
)]
#[case(
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n      InvocationParameter: \"\"\n",
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n"
)]
#[case(
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n      DisplayName: \"\"\n",
    "  InstallationMetadata:\n    Files:\n    - RelativeFilePath: app.exe\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: \"\"\n    Publisher: Contoso\n",
    "  AppsAndFeaturesEntries:\n  - Publisher: Contoso\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n    Publisher: \"\"\n",
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n    DisplayVersion: \"\"\n",
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n    ProductCode: \"\"\n",
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n    UpgradeCode: \"\"\n",
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n"
)]
#[case(
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n    InstallerType: \"\"\n",
    "  AppsAndFeaturesEntries:\n  - DisplayName: App\n"
)]
#[case(
    "  InstallerSwitches:\n    Silent: \"\"\n",
    "  InstallerSwitches: {}\n"
)]
#[case(
    "  InstallerSwitches:\n    SilentWithProgress: \"\"\n",
    "  InstallerSwitches: {}\n"
)]
#[case(
    "  InstallerSwitches:\n    Interactive: \"\"\n",
    "  InstallerSwitches: {}\n"
)]
#[case(
    "  InstallerSwitches:\n    InstallLocation: \"\"\n",
    "  InstallerSwitches: {}\n"
)]
#[case("  InstallerSwitches:\n    Log: \"\"\n", "  InstallerSwitches: {}\n")]
#[case(
    "  InstallerSwitches:\n    Upgrade: \"\"\n",
    "  InstallerSwitches: {}\n"
)]
#[case(
    "  InstallerSwitches:\n    Custom: \"\"\n",
    "  InstallerSwitches: {}\n"
)]
#[case(
    "  InstallerSwitches:\n    Repair: \"\"\n",
    "  InstallerSwitches: {}\n"
)]
fn empty_nested_installer_field(#[case] with_empty: &str, #[case] omitted: &str) {
    assert_eq!(
        installer_manifest("", with_empty),
        installer_manifest("", omitted)
    );
}

#[rstest]
fn empty_default_locale_field(
    #[values(
        "PublisherUrl",
        "PublisherSupportUrl",
        "PrivacyUrl",
        "Author",
        "PackageUrl",
        "LicenseUrl",
        "Copyright",
        "CopyrightUrl",
        "Description",
        "Moniker",
        "ReleaseNotes",
        "ReleaseNotesUrl",
        "PurchaseUrl",
        "InstallationNotes"
    )]
    field: &str,
    #[values("\"\"", "''")] empty: &str,
) {
    assert_eq!(
        default_locale_manifest(&format!("{field}: {empty}\n")),
        default_locale_manifest("")
    );
}

#[rstest]
fn empty_locale_field(
    #[values(
        "Publisher",
        "PublisherUrl",
        "PublisherSupportUrl",
        "PrivacyUrl",
        "Author",
        "PackageName",
        "PackageUrl",
        "License",
        "LicenseUrl",
        "Copyright",
        "CopyrightUrl",
        "ShortDescription",
        "Description",
        "ReleaseNotes",
        "ReleaseNotesUrl",
        "PurchaseUrl",
        "InstallationNotes"
    )]
    field: &str,
    #[values("\"\"", "''")] empty: &str,
) {
    assert_eq!(
        locale_manifest(&format!("{field}: {empty}\n")),
        locale_manifest("")
    );
}

/// Each case gives a locale's fields with a nested `""`, and the same fields with that value left
/// out.
#[rstest]
#[case(
    "Agreements:\n- AgreementLabel: \"\"\n  Agreement: Terms\n",
    "Agreements:\n- Agreement: Terms\n"
)]
#[case(
    "Agreements:\n- AgreementLabel: Label\n  Agreement: \"\"\n",
    "Agreements:\n- AgreementLabel: Label\n"
)]
#[case(
    "Agreements:\n- AgreementLabel: Label\n  AgreementUrl: \"\"\n",
    "Agreements:\n- AgreementLabel: Label\n"
)]
#[case(
    "Documentations:\n- DocumentLabel: \"\"\n  DocumentUrl: https://example.com\n",
    "Documentations:\n- DocumentUrl: https://example.com\n"
)]
#[case(
    "Documentations:\n- DocumentLabel: Docs\n  DocumentUrl: \"\"\n",
    "Documentations:\n- DocumentLabel: Docs\n"
)]
#[case(
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n  IconResolution: \"\"\n",
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n"
)]
#[case(
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n  IconTheme: \"\"\n",
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n"
)]
#[case(
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n  IconSha256: \"\"\n",
    "Icons:\n- IconUrl: https://example.com/icon.png\n  IconFileType: png\n"
)]
fn empty_nested_locale_field(#[case] with_empty: &str, #[case] omitted: &str) {
    assert_eq!(
        default_locale_manifest(with_empty),
        default_locale_manifest(omitted)
    );
    assert_eq!(locale_manifest(with_empty), locale_manifest(omitted));
}

/// A required field has no `None` to fall back to, so `""` still fails, as it does in WinGet.
#[test]
fn empty_required_field_is_rejected() {
    let yaml = "PackageIdentifier: Contoso.App\n\
                PackageVersion: 1.0.0\n\
                PackageLocale: en-US\n\
                Publisher: \"\"\n\
                PackageName: App\n\
                License: MIT\n\
                ShortDescription: An app\n\
                ManifestType: defaultLocale\n\
                ManifestVersion: 1.10.0\n";

    assert!(serde_yaml::from_str::<DefaultLocaleManifest>(yaml).is_err());
}

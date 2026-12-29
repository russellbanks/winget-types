//! Checks that every string the manifest schema limits with `minLength`, `maxLength` or `pattern`
//! accepts what the schema accepts and nothing else.
//!
//! This covers the fields that don't have a type named after them, whose own tests check the rule.

#![cfg(feature = "serde")]

use rstest::rstest;
use winget_types::{
    DefaultLocaleManifest, InstallerManifest, LengthError, LocaleManifest,
    installer::authentication::{AuthenticationScope, Resource},
};

const HASH: &str = "DC0B8107F389781CE874597D4AD6470BEDD554C7F29A484C776A391591C374BD";

/// Reads an installer manifest with `line` at its root.
fn read_installer(line: &str) -> Result<InstallerManifest, serde_yaml::Error> {
    serde_yaml::from_str(&format!(
        "PackageIdentifier: Contoso.App\nPackageVersion: 1.2.3\n{line}\nInstallers:\n\
         - Architecture: x64\n  InstallerUrl: https://example.com/app.exe\n  InstallerSha256: \
         {HASH}\nManifestType: installer\nManifestVersion: 1.28.0\n"
    ))
}

fn locale_yaml(line: &str) -> String {
    format!(
        "PackageIdentifier: Contoso.App\nPackageVersion: 1.2.3\nPackageLocale: en-US\n\
         Publisher: Contoso\nPackageName: App\nLicense: MIT\nShortDescription: An app\n{line}\n\
         ManifestVersion: 1.28.0\n"
    )
}

/// Returns `count` characters that are each 2 bytes, to check that it's characters that are
/// counted.
fn chars(count: usize) -> String {
    "é".repeat(count)
}

fn ascii(count: usize) -> String {
    "a".repeat(count)
}

fn dsc_v3_type(count: usize) -> String {
    format!("a/{}", "b".repeat(count - 2))
}

/// `template` is a line of a manifest, where `VALUE` stands for the string.
#[rstest]
#[case::product_code("ProductCode: VALUE", 255, chars)]
#[case::windows_features("Dependencies: {WindowsFeatures: [VALUE]}", 128, chars)]
#[case::windows_libraries("Dependencies: {WindowsLibraries: [VALUE]}", 128, chars)]
#[case::external_dependencies("Dependencies: {ExternalDependencies: [VALUE]}", 128, chars)]
#[case::entry_display_name("AppsAndFeaturesEntries: [{DisplayName: VALUE}]", 256, chars)]
#[case::entry_publisher("AppsAndFeaturesEntries: [{Publisher: VALUE}]", 256, chars)]
#[case::entry_display_version("AppsAndFeaturesEntries: [{DisplayVersion: VALUE}]", 128, chars)]
#[case::entry_product_code("AppsAndFeaturesEntries: [{ProductCode: VALUE}]", 255, chars)]
#[case::entry_upgrade_code("AppsAndFeaturesEntries: [{UpgradeCode: VALUE}]", 255, chars)]
#[case::nested_installer_path("NestedInstallerFiles: [{RelativeFilePath: VALUE}]", 512, chars)]
#[case::default_install_location(
    "InstallationMetadata: {DefaultInstallLocation: VALUE}",
    2048,
    chars
)]
#[case::installed_file_path(
    "InstallationMetadata: {Files: [{RelativeFilePath: VALUE}]}",
    2048,
    chars
)]
#[case::invocation_parameter(
    "InstallationMetadata: {Files: [{RelativeFilePath: a, InvocationParameter: VALUE}]}",
    2048,
    chars
)]
#[case::installed_file_display_name(
    "InstallationMetadata: {Files: [{RelativeFilePath: a, DisplayName: VALUE}]}",
    256,
    chars
)]
#[case::authentication_resource(
    "Authentication: {AuthenticationType: microsoftEntraId, MicrosoftEntraIdAuthenticationInfo: \
     {Resource: VALUE}}",
    512,
    chars
)]
#[case::authentication_scope(
    "Authentication: {AuthenticationType: microsoftEntraId, MicrosoftEntraIdAuthenticationInfo: \
     {Scope: VALUE}}",
    512,
    chars
)]
#[case::powershell_module_name(
    "DesiredStateConfiguration: {PowerShell: [{RepositoryUrl: 'https://example.com', ModuleName: \
     VALUE, Resources: []}]}",
    100,
    ascii
)]
#[case::powershell_resource_name(
    "DesiredStateConfiguration: {PowerShell: [{RepositoryUrl: 'https://example.com', ModuleName: \
     M, Resources: [{Name: VALUE}]}]}",
    100,
    ascii
)]
#[case::dsc_v3_resource_type(
    "DesiredStateConfiguration: {DSCv3: {Resources: [{Type: VALUE}]}}",
    256,
    dsc_v3_type
)]
fn installer_manifest_max_length(
    #[case] template: &str,
    #[case] max: usize,
    #[case] value: fn(usize) -> String,
) {
    let read = |count| read_installer(&template.replace("VALUE", &value(count)));

    read(max).unwrap();
    assert_too_long(read(max + 1), max);
}

#[test]
fn installer_product_code_max_length() {
    let read = |count| {
        serde_yaml::from_str::<InstallerManifest>(&format!(
            "PackageIdentifier: Contoso.App\nPackageVersion: 1.2.3\nInstallers:\n\
             - Architecture: x64\n  InstallerUrl: https://example.com/app.exe\n  InstallerSha256: \
             {HASH}\n  ProductCode: {}\nManifestType: installer\nManifestVersion: 1.28.0\n",
            chars(count)
        ))
    };

    read(255).unwrap();
    assert_too_long(read(256), 255);
}

#[rstest]
#[case::agreement_label("Agreements: [{AgreementLabel: VALUE}]", 100)]
#[case::agreement_text("Agreements: [{Agreement: VALUE}]", 10_000)]
fn locale_manifest_max_length(#[case] template: &str, #[case] max: usize) {
    let yaml = |count| locale_yaml(&template.replace("VALUE", &chars(count)));

    assert!(serde_yaml::from_str::<DefaultLocaleManifest>(&yaml(max)).is_ok());
    assert_too_long(
        serde_yaml::from_str::<DefaultLocaleManifest>(&yaml(max + 1)),
        max,
    );
    assert!(serde_yaml::from_str::<LocaleManifest>(&yaml(max)).is_ok());
    assert_too_long(serde_yaml::from_str::<LocaleManifest>(&yaml(max + 1)), max);
}

/// An empty optional value is the same as leaving it out, so this is only for the values that are
/// required or in a list.
#[rstest]
#[case::windows_features("Dependencies: {WindowsFeatures: ['']}")]
#[case::windows_libraries("Dependencies: {WindowsLibraries: ['']}")]
#[case::external_dependencies("Dependencies: {ExternalDependencies: ['']}")]
#[case::nested_installer_path("NestedInstallerFiles: [{RelativeFilePath: ''}]")]
#[case::installed_file_path("InstallationMetadata: {Files: [{RelativeFilePath: ''}]}")]
#[case::powershell_module_name(
    "DesiredStateConfiguration: {PowerShell: [{RepositoryUrl: 'https://example.com', ModuleName: \
     '', Resources: []}]}"
)]
#[case::powershell_resource_name(
    "DesiredStateConfiguration: {PowerShell: [{RepositoryUrl: 'https://example.com', ModuleName: \
     M, Resources: [{Name: ''}]}]}"
)]
#[case::dsc_v3_resource_type("DesiredStateConfiguration: {DSCv3: {Resources: [{Type: ''}]}}")]
fn required_values_must_not_be_empty(#[case] line: &str) {
    let message = read_installer(line).unwrap_err().to_string();

    assert!(message.contains("must not be empty"), "{message}");
}

/// Both are optional, so an empty value in a manifest is the same as leaving it out.
#[test]
fn authentication_strings_must_not_be_empty() {
    assert_eq!("".parse::<Resource>(), Err(LengthError::Empty));
    assert_eq!("".parse::<AuthenticationScope>(), Err(LengthError::Empty));
}

/// The schema allows a display version that's only whitespace, but nothing is left of it once it's
/// trimmed.
#[rstest]
fn blank_display_version_is_none(#[values("''", "' '", "\"\\t \"")] version: &str) {
    let read = |entry: &str| read_installer(&format!("AppsAndFeaturesEntries: [{{{entry}}}]"));

    assert_eq!(
        read(&format!("DisplayName: App, DisplayVersion: {version}")).unwrap(),
        read("DisplayName: App").unwrap()
    );
}

fn read_module_name(name: &str) -> Result<InstallerManifest, serde_yaml::Error> {
    read_installer(&format!(
        "DesiredStateConfiguration: {{PowerShell: [{{RepositoryUrl: 'https://example.com', \
         ModuleName: '{name}', Resources: []}}]}}"
    ))
}

#[rstest]
fn valid_powershell_module_name(
    #[values("Module", "Contoso.Module", "Contoso-Module_2", "1.2-3", "_")] name: &str,
) {
    read_module_name(name).unwrap();
}

#[rstest]
fn invalid_powershell_module_name(
    #[values(
        ".Module",
        "Module.",
        "Contoso..Module",
        "Contoso.-Module",
        "A B",
        "A/B",
        "é"
    )]
    name: &str,
) {
    assert!(read_module_name(name).is_err());
}

fn read_resource_name(name: &str) -> Result<InstallerManifest, serde_yaml::Error> {
    read_installer(&format!(
        "DesiredStateConfiguration: {{PowerShell: [{{RepositoryUrl: 'https://example.com', \
         ModuleName: M, Resources: [{{Name: '{name}'}}]}}]}}"
    ))
}

#[rstest]
fn valid_powershell_resource_name(#[values("R", "Resource-Name_2", "R-")] name: &str) {
    read_resource_name(name).unwrap();
}

#[rstest]
fn invalid_powershell_resource_name(
    #[values("1Resource", "_Resource", "-Resource", "A.B", "A B", "Ré")] name: &str,
) {
    assert!(read_resource_name(name).is_err());
}

fn read_dsc_v3_type(resource_type: &str) -> Result<InstallerManifest, serde_yaml::Error> {
    read_installer(&format!(
        "DesiredStateConfiguration: {{DSCv3: {{Resources: [{{Type: '{resource_type}'}}]}}}}"
    ))
}

#[rstest]
fn valid_dsc_v3_resource_type(
    #[values("Contoso/Resource", "Contoso.App/R", "Contoso.App.Part_2/R", "1/2")]
    resource_type: &str,
) {
    read_dsc_v3_type(resource_type).unwrap();
}

#[rstest]
fn invalid_dsc_v3_resource_type(
    #[values(
        "Resource",
        "/Resource",
        "Contoso/",
        "Contoso/App/Resource",
        "Contoso..App/R",
        "A.B.C.D/R",
        "Contoso/App.Resource",
        "Contoso-App/R",
        "Contosé/R"
    )]
    resource_type: &str,
) {
    assert!(read_dsc_v3_type(resource_type).is_err());
}

#[track_caller]
fn assert_too_long<T>(result: Result<T, serde_yaml::Error>, max: usize) {
    let message = result
        .err()
        .expect("a string that's too long is rejected")
        .to_string();
    assert!(
        message.contains(&format!("must not have more than {max} characters")),
        "{message}"
    );
}

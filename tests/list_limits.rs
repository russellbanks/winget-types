//! Checks that every list the manifest schema limits with `maxItems` accepts that many items and no
//! more.

#![cfg(feature = "serde")]

use std::fmt::Write;

use rstest::rstest;
use winget_types::{DefaultLocaleManifest, InstallerManifest, LocaleManifest};

const HASH: &str = "DC0B8107F389781CE874597D4AD6470BEDD554C7F29A484C776A391591C374BD";

/// Returns a YAML flow sequence of `count` items, each made from its index.
fn list(count: usize, item: impl Fn(usize) -> String) -> String {
    let items = (0..count).map(item).collect::<Vec<_>>();
    format!("[{}]", items.join(", "))
}

fn installer(index: usize) -> String {
    format!(
        "{{Architecture: x64, InstallerUrl: 'https://example.com/{index}', InstallerSha256: \
         {HASH}}}"
    )
}

/// Returns an installer manifest with `line` at its root and `installers` installers.
fn installer_manifest(line: &str, installers: usize) -> String {
    let mut yaml = String::from("PackageIdentifier: Contoso.App\nPackageVersion: 1.2.3\n");
    writeln!(yaml, "{line}").unwrap();
    writeln!(yaml, "Installers: {}", list(installers, installer)).unwrap();
    yaml.push_str("ManifestType: installer\nManifestVersion: 1.28.0\n");
    yaml
}

/// `template` is a line of a manifest, where `LIST` stands for the list.
#[rstest]
#[case::nested_installer_files("NestedInstallerFiles: LIST", 1024, |i| format!("{{RelativeFilePath: {i}.exe}}"))]
#[case::success_codes("InstallerSuccessCodes: LIST", 16, |i| format!("{}", i + 1))]
#[case::expected_return_codes(
    "ExpectedReturnCodes: LIST",
    128,
    |i| format!("{{InstallerReturnCode: {}, ReturnResponse: custom}}", i + 1)
)]
#[case::commands("Commands: LIST", 16, |i| format!("c{i}"))]
#[case::protocols("Protocols: LIST", 64, |i| format!("p{i}"))]
#[case::file_extensions("FileExtensions: LIST", 512, |i| format!("e{i}"))]
#[case::windows_features("Dependencies: {WindowsFeatures: LIST}", 16, |i| format!("f{i}"))]
#[case::windows_libraries("Dependencies: {WindowsLibraries: LIST}", 16, |i| format!("l{i}"))]
#[case::package_dependencies(
    "Dependencies: {PackageDependencies: LIST}",
    16,
    |i| format!("{{PackageIdentifier: Contoso.P{i}}}")
)]
#[case::external_dependencies("Dependencies: {ExternalDependencies: LIST}", 16, |i| format!("x{i}"))]
#[case::allowed_markets("Markets: {AllowedMarkets: LIST}", 256, market)]
#[case::excluded_markets("Markets: {ExcludedMarkets: LIST}", 256, market)]
#[case::apps_and_features_entries(
    "AppsAndFeaturesEntries: LIST",
    128,
    |i| format!("{{DisplayName: App {i}}}")
)]
#[case::installed_files(
    "InstallationMetadata: {Files: LIST}",
    2048,
    |i| format!("{{RelativeFilePath: {i}.exe}}")
)]
#[case::powershell_modules(
    "DesiredStateConfiguration: {PowerShell: LIST}",
    16,
    |i| format!("{{RepositoryUrl: 'https://example.com', ModuleName: M{i}, Resources: [{{Name: R}}]}}")
)]
#[case::powershell_resources(
    "DesiredStateConfiguration: {PowerShell: [{RepositoryUrl: 'https://example.com', ModuleName: M, \
     Resources: LIST}]}",
    64,
    |i| format!("{{Name: R{i}}}")
)]
#[case::dsc_v3_resources(
    "DesiredStateConfiguration: {DSCv3: {Resources: LIST}}",
    128,
    |i| format!("{{Type: Contoso/R{i}}}")
)]
fn installer_manifest_lists(
    #[case] template: &str,
    #[case] max: usize,
    #[case] item: fn(usize) -> String,
) {
    let read = |count| {
        let line = template.replace("LIST", &list(count, item));
        serde_yaml::from_str::<InstallerManifest>(&installer_manifest(&line, 1))
    };

    read(max).unwrap();
    assert_too_many(&read(max + 1).unwrap_err(), max);
}

#[test]
fn installers() {
    let read = |count| serde_yaml::from_str::<InstallerManifest>(&installer_manifest("", count));

    assert_eq!(read(1024).unwrap().installers.len(), 1024);
    assert_too_many(&read(1025).unwrap_err(), 1024);
}

#[rstest]
#[case::tags("Tags", 16, |i| format!("t{i}"))]
#[case::agreements("Agreements", 128, |i| format!("{{AgreementLabel: A{i}}}"))]
#[case::documentations("Documentations", 256, |i| format!("{{DocumentLabel: D{i}}}"))]
#[case::icons(
    "Icons",
    1024,
    |i| format!("{{IconUrl: 'https://example.com/{i}', IconFileType: png}}")
)]
fn locale_manifest_lists(#[case] key: &str, #[case] max: usize, #[case] item: fn(usize) -> String) {
    let yaml = |count| {
        format!(
            "PackageIdentifier: Contoso.App\nPackageVersion: 1.2.3\nPackageLocale: en-US\n\
             Publisher: Contoso\nPackageName: App\nLicense: MIT\nShortDescription: An app\n\
             {key}: {}\nManifestVersion: 1.28.0\n",
            list(count, item)
        )
    };
    let default_locale = |count| serde_yaml::from_str::<DefaultLocaleManifest>(&yaml(count));
    let locale = |count| serde_yaml::from_str::<LocaleManifest>(&yaml(count));

    assert!(default_locale(max).is_ok());
    assert_too_many(&default_locale(max + 1).err().unwrap(), max);
    assert!(locale(max).is_ok());
    assert_too_many(&locale(max + 1).err().unwrap(), max);
}

fn market(index: usize) -> String {
    // Quoted, as YAML reads `NO` as a boolean
    let letter = |n: usize| char::from(b'A' + u8::try_from(n).unwrap());
    format!("'{}{}'", letter(index / 26), letter(index % 26))
}

#[track_caller]
fn assert_too_many(error: &serde_yaml::Error, max: usize) {
    let message = error.to_string();
    assert!(
        message.contains(&format!("must not have more than {max} ")),
        "{message}"
    );
}

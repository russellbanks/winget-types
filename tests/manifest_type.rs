//! Checks that each manifest only reads a file whose `ManifestType` is its own, as the manifest
//! schema gives the field a fixed value.

#![cfg(feature = "serde")]

use std::collections::BTreeMap;

use rstest::rstest;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use winget_types::{
    DefaultLocaleManifest, InstallerManifest, LocaleManifest, Manifest, VersionManifest,
};

const VERSION: &str = include_str!("fixtures/version.yaml");
const DEFAULT_LOCALE: &str = include_str!("fixtures/default_locale.yaml");
const LOCALE: &str = include_str!("fixtures/locale.yaml");
const INSTALLER: &str = include_str!("fixtures/installer_multi.yaml");

/// Reads `fixture` as `T` with the value of its `ManifestType` replaced.
fn read_with_type<T: DeserializeOwned>(
    fixture: &str,
    own_type: &str,
    manifest_type: &str,
) -> Result<T, serde_yaml::Error> {
    let line = format!("ManifestType: {own_type}");
    assert!(fixture.contains(&line));

    serde_yaml::from_str(&fixture.replace(&line, &format!("ManifestType: {manifest_type}")))
}

#[track_caller]
fn assert_only_reads_own_type<T: Manifest + DeserializeOwned>(fixture: &str, own_type: &str) {
    for manifest_type in ["installer", "defaultLocale", "locale", "version"] {
        let result = read_with_type::<T>(fixture, own_type, manifest_type);

        if manifest_type == own_type {
            assert!(result.is_ok(), "{manifest_type} was rejected");
        } else {
            let error = result.err().expect(manifest_type);
            assert_starts_with(
                &error,
                &format!("ManifestType: manifest type must be {} but is ", T::TYPE),
            );
            assert_has_line(&error);
        }
    }
}

#[test]
fn installer_manifest() {
    assert_only_reads_own_type::<InstallerManifest>(INSTALLER, "installer");
}

#[test]
fn default_locale_manifest() {
    assert_only_reads_own_type::<DefaultLocaleManifest>(DEFAULT_LOCALE, "defaultLocale");
}

#[test]
fn locale_manifest() {
    assert_only_reads_own_type::<LocaleManifest>(LOCALE, "locale");
}

#[test]
fn version_manifest() {
    assert_only_reads_own_type::<VersionManifest>(VERSION, "version");
}

/// A default locale manifest has every value that a locale manifest needs, so only its type tells
/// them apart.
#[test]
fn default_locale_file_is_not_a_locale_manifest() {
    assert!(serde_yaml::from_str::<LocaleManifest>(DEFAULT_LOCALE).is_err());
}

#[track_caller]
fn assert_missing_type_is_written<T: Serialize + DeserializeOwned>(fixture: &str, own_type: &str) {
    let fixture = fixture.replace("\r\n", "\n");
    let without_type = fixture.replace(&format!("ManifestType: {own_type}\n"), "");
    assert_ne!(without_type, fixture);

    let manifest = serde_yaml::from_str::<T>(&without_type).unwrap();

    assert_eq!(serde_yaml::to_string(&manifest).unwrap(), fixture);
}

#[test]
fn missing_type_is_written() {
    assert_missing_type_is_written::<InstallerManifest>(INSTALLER, "installer");
    assert_missing_type_is_written::<DefaultLocaleManifest>(DEFAULT_LOCALE, "defaultLocale");
    assert_missing_type_is_written::<LocaleManifest>(LOCALE, "locale");
    assert_missing_type_is_written::<VersionManifest>(VERSION, "version");
}

#[rstest]
#[case::unknown("package", "unknown variant `package`")]
#[case::wrong_case("Version", "unknown variant `Version`")]
#[case::empty("''", "unknown variant ``")]
#[case::blank("", "unknown variant ``")]
#[case::null("null", "unknown variant")]
#[case::list("[version]", "invalid type: sequence")]
fn invalid_type(#[case] manifest_type: &str, #[case] expected: &str) {
    let error = read_with_type::<VersionManifest>(VERSION, "version", manifest_type).unwrap_err();

    assert_starts_with(&error, &format!("ManifestType: {expected}"));
}

#[rstest]
#[case::not_a_digit("1.x.0", "manifest version part must only have digits")]
#[case::empty("''", "manifest version part must not be empty")]
#[case::blank("", "manifest version part must not be empty")]
#[case::float("1.28", "manifest version must have a patch part")]
#[case::integer("1", "manifest version must have a minor part")]
#[case::negative_integer("-1", "manifest version")]
#[case::boolean("true", "manifest version part must only have digits")]
#[case::list("[1.28.0]", "invalid type: sequence")]
fn invalid_version(#[case] manifest_version: &str, #[case] expected: &str) {
    let yaml = VERSION.replace(
        "ManifestVersion: 1.28.0",
        &format!("ManifestVersion: {manifest_version}"),
    );
    assert_ne!(yaml, VERSION);

    let error = serde_yaml::from_str::<VersionManifest>(&yaml).unwrap_err();

    assert_starts_with(&error, &format!("ManifestVersion: {expected}"));
}

#[track_caller]
fn assert_starts_with(error: &serde_yaml::Error, expected: &str) {
    let message = error.to_string();
    assert!(message.starts_with(expected), "{message}");
}

#[test]
fn errors_have_the_line() {
    let yaml = VERSION.replace("ManifestVersion: 1.28.0", "ManifestVersion: 1.28");
    assert_ne!(yaml, VERSION);

    let error = serde_yaml::from_str::<VersionManifest>(&yaml).unwrap_err();

    assert_has_line(&error);
}

#[track_caller]
fn assert_has_line(error: &serde_yaml::Error) {
    assert!(error.to_string().contains(" at line "), "{error}");
}

// The tests below check what serde's `flatten` changes. `InstallerManifest` isn't in them, as its
// return codes and capabilities are flattened.

/// The values are ones that serde can't buffer, so they can only be skipped.
#[rstest]
#[case::tag("!tag value")]
#[case::large_integer("99999999999999999999999")]
fn unknown_keys_are_ignored(#[case] value: &str) {
    fn read<T: DeserializeOwned>(fixture: &str, value: &str) {
        let yaml = format!("{}\nUnknown: {value}\n", fixture.trim_end());

        if let Err(error) = serde_yaml::from_str::<T>(&yaml) {
            panic!("{error}");
        }
    }

    read::<DefaultLocaleManifest>(DEFAULT_LOCALE, value);
    read::<LocaleManifest>(LOCALE, value);
    read::<VersionManifest>(VERSION, value);
}

#[test]
fn wrapper_collects_only_unknown_keys() {
    #[derive(Serialize, Deserialize)]
    struct Wrapper<T> {
        #[serde(flatten)]
        manifest: T,
        #[serde(flatten)]
        unknown: BTreeMap<String, serde_yaml::Value>,
    }

    #[track_caller]
    fn check<T: Serialize + DeserializeOwned>(fixture: &str) {
        let yaml = format!("{}\nUnknown: 1\n", fixture.replace("\r\n", "\n").trim_end());

        let wrapper = serde_yaml::from_str::<Wrapper<T>>(&yaml).unwrap();

        assert_eq!(wrapper.unknown.keys().collect::<Vec<_>>(), ["Unknown"]);
        assert_eq!(serde_yaml::to_string(&wrapper).unwrap(), yaml);
    }

    check::<DefaultLocaleManifest>(DEFAULT_LOCALE);
    check::<LocaleManifest>(LOCALE);
    check::<VersionManifest>(VERSION);
}

/// postcard doesn't write the names of the fields, so it needs to know how many there are.
#[test]
fn version_manifest_round_trips_through_a_binary_format() {
    let manifest = serde_yaml::from_str::<VersionManifest>(VERSION).unwrap();

    let bytes = postcard::to_allocvec(&manifest).unwrap();

    assert_eq!(
        postcard::from_bytes::<VersionManifest>(&bytes).unwrap(),
        manifest
    );
}

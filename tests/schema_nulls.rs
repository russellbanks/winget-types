//! Checks every place where the WinGet schemas allow `null`.
//!
//! The places are found by walking the schemas in `fixtures/schemas`, which are copied from
//! [winget-cli]. They have to be for the manifest version that the crate follows, so a new version
//! needs its own schemas, and any fields it adds are checked too.
//!
//! [winget-cli]: https://github.com/microsoft/winget-cli/tree/master/schemas/JSON/manifests

#![cfg(feature = "serde")]

use std::collections::BTreeMap;

use serde::{Serialize, de::DeserializeOwned};
use serde_yaml::{Mapping, Value};
use winget_types::{
    DefaultLocaleManifest, InstallerManifest, LocaleManifest, ManifestVersion, VersionManifest,
};

/// A place where a schema allows `null`.
struct Place {
    /// The path to the place, such as `Installers[].Commands`.
    path: String,
    /// A manifest with `null` there.
    null: Value,
    /// The same manifest with nothing there.
    left_out: Value,
    /// The same manifest with a valid value there.
    valid: Value,
}

/// Makes a manifest with a value in one place, or with nothing there.
type Build<'a> = &'a dyn Fn(Option<Value>) -> Value;

struct Schema(Value);

impl Schema {
    /// Follows a `$ref` to the definition that it names.
    fn resolve<'schema>(&'schema self, schema: &'schema Value) -> &'schema Value {
        let Some(reference) = schema.get("$ref").and_then(Value::as_str) else {
            return schema;
        };

        reference
            .strip_prefix("#/definitions/")
            .and_then(|name| self.0["definitions"].get(name))
            .unwrap_or_else(|| panic!("no definition for {reference}"))
    }

    /// Finds the places at and below `path` that allow `null`.
    fn find_nulls(&self, path: &str, schema: &Value, build: Build<'_>, places: &mut Vec<Place>) {
        let schema = self.resolve(schema);

        if has_type(schema, "null") {
            places.push(Place {
                path: path.to_owned(),
                null: build(Some(Value::Null)),
                left_out: build(None),
                valid: build(Some(self.valid_value(path, schema))),
            });
        }

        if has_type(schema, "object") {
            let required = self.required_properties(path, schema);

            for (name, property) in properties(schema) {
                let build = |value| {
                    let mut object = required.clone();
                    object.remove(name);
                    if let Some(value) = value {
                        object.insert(name.into(), value);
                    }
                    build(Some(object.into()))
                };
                self.find_nulls(&join(path, name), property, &build, places);
            }

            // An object must have one of these, so an empty list stands in for leaving it out
            for (name, property) in alternatives(schema).flat_map(properties) {
                let build = |value: Option<Value>| {
                    let value = value.unwrap_or_else(|| Value::Sequence(Vec::new()));
                    build(Some(Mapping::from_iter([(name.into(), value)]).into()))
                };
                self.find_nulls(&join(path, name), property, &build, places);
            }
        }

        if has_type(schema, "array") {
            let build = |item: Option<Value>| build(Some(item.into_iter().collect()));
            self.find_nulls(&format!("{path}[]"), &schema["items"], &build, places);
        }
    }

    /// Returns a value that both the schema and the crate accept.
    fn valid_value(&self, path: &str, schema: &Value) -> Value {
        let schema = self.resolve(schema);

        if let Some(value) = schema.get("const").or_else(|| schema.get("default")) {
            value.clone()
        } else if let Some(values) = schema.get("enum") {
            values[0].clone()
        } else if has_type(schema, "object") {
            let mut object = self.required_properties(path, schema);
            if object.is_empty() {
                // An empty object is the same as leaving it out, so give it something to keep
                let (name, property) = properties(schema)
                    .chain(alternatives(schema).flat_map(properties))
                    .next()
                    .unwrap_or_else(|| panic!("{path} has no properties"));
                object.insert(name.into(), self.valid_value(&join(path, name), property));
            }
            object.into()
        } else if has_type(schema, "array") {
            vec![self.valid_value(&format!("{path}[]"), &schema["items"])].into()
        } else if has_type(schema, "boolean") {
            true.into()
        } else if has_type(schema, "integer") {
            1.into()
        } else {
            valid_string(path).into()
        }
    }

    fn required_properties(&self, path: &str, schema: &Value) -> Mapping {
        let required = schema.get("required").and_then(Value::as_sequence);

        required
            .into_iter()
            .flatten()
            .map(|name| {
                let path = join(path, name.as_str().unwrap());
                let value = self.valid_value(&path, &schema["properties"][name]);
                (name.clone(), value)
            })
            .collect()
    }
}

fn has_type(schema: &Value, name: &str) -> bool {
    match &schema["type"] {
        Value::String(r#type) => r#type == name,
        Value::Sequence(types) => types.iter().any(|r#type| r#type.as_str() == Some(name)),
        _ => panic!("no type in {schema:?}"),
    }
}

fn properties(schema: &Value) -> impl Iterator<Item = (&str, &Value)> {
    schema
        .get("properties")
        .and_then(Value::as_mapping)
        .into_iter()
        .flatten()
        .map(|(name, property)| (name.as_str().unwrap(), property))
}

/// Returns the schemas that an object must match exactly one of.
fn alternatives(schema: &Value) -> impl Iterator<Item = &Value> {
    schema
        .get("oneOf")
        .and_then(Value::as_sequence)
        .into_iter()
        .flatten()
}

fn join(path: &str, name: &str) -> String {
    if path.is_empty() {
        name.to_owned()
    } else {
        format!("{path}.{name}")
    }
}

/// Returns a valid string for the field at `path`, as the schemas only give a pattern or a length.
fn valid_string(path: &str) -> &'static str {
    let name = path.rsplit('.').next().unwrap().trim_end_matches("[]");

    match name {
        "PackageIdentifier" => "Contoso.App",
        "MinimumOSVersion" => "10.0.17763.0",
        "ReleaseDate" => "2024-01-02",
        "PackageFamilyName" => "Contoso.App_8wekyb3d8bbwe",
        "Capabilities" => "internetClient",
        "RestrictedCapabilities" => "runFullTrust",
        "AllowedMarkets" | "ExcludedMarkets" => "US",
        "Type" => "Contoso.App/Resource",
        _ if name.ends_with("Locale") => "en-US",
        _ if name.ends_with("Url") => "https://example.com/",
        _ if name.ends_with("Sha256") => {
            "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
        }
        _ => "Example",
    }
}

/// Reads a manifest and writes it again, as locale manifests can only be compared as text.
fn read<M: Serialize + DeserializeOwned>(manifest: &Value) -> Result<String, String> {
    let yaml = serde_yaml::to_string(manifest).unwrap();

    serde_yaml::from_str::<M>(&yaml)
        .map(|manifest| serde_yaml::to_string(&manifest).unwrap())
        .map_err(|error| error.to_string())
}

/// Checks that `null` is read the same as leaving the value out, in every place that the schema
/// allows it apart from `exceptions`.
#[track_caller]
fn check_nulls<M: Serialize + DeserializeOwned>(schema: &str, exceptions: &[&str]) {
    let schema = Schema(serde_yaml::from_str(schema).unwrap());
    assert_eq!(
        schema.0["properties"]["ManifestVersion"]["default"].as_str(),
        Some(&*ManifestVersion::DEFAULT.to_string()),
        "the schema is for another manifest version, so it needs to be updated"
    );

    let mut places = Vec::new();
    schema.find_nulls("", &schema.0, &Option::unwrap_or_default, &mut places);

    let mut failures = BTreeMap::new();
    for place in places {
        let null = read::<M>(&place.null);
        let left_out = read::<M>(&place.left_out);
        let valid = read::<M>(&place.valid);

        // A field that the crate doesn't have is ignored, which would make `null` seem to work
        assert!(
            valid.is_ok() && valid != left_out,
            "{} doesn't keep a valid value: {valid:?}",
            place.path
        );

        if null.is_err() || null != left_out {
            failures.insert(place.path, null);
        }
    }

    assert!(
        failures.keys().eq(exceptions),
        "expected only {exceptions:?} to fail, but these did: {failures:#?}"
    );
}

#[test]
fn installer() {
    check_nulls::<InstallerManifest>(
        include_str!("fixtures/schemas/installer.json"),
        // These only allow `null` because they share the definition of an optional URL. The field
        // is required, so there's nothing to read `null` as.
        &[
            "DesiredStateConfiguration.PowerShell[].RepositoryUrl",
            "Installers[].DesiredStateConfiguration.PowerShell[].RepositoryUrl",
        ],
    );
}

/// A tag only allows `null` because the default locale schema uses the same definition for the
/// moniker, which is optional. An empty tag isn't valid, so there's nothing to read `null` as.
const TAG: &[&str] = &["Tags[]"];

#[test]
fn default_locale() {
    check_nulls::<DefaultLocaleManifest>(include_str!("fixtures/schemas/defaultLocale.json"), TAG);
}

#[test]
fn locale() {
    check_nulls::<LocaleManifest>(include_str!("fixtures/schemas/locale.json"), TAG);
}

#[test]
fn version() {
    check_nulls::<VersionManifest>(include_str!("fixtures/schemas/version.json"), &[]);
}

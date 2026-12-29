mod dsc_v3;
mod dsc_v3_resource;
mod dsc_v3_resource_type;
mod powershell_module;
mod powershell_module_name;
mod powershell_resource;
mod powershell_resource_name;

pub use dsc_v3::DscV3;
pub use dsc_v3_resource::{DscV3Resource, DscV3Resources};
pub use dsc_v3_resource_type::{DscV3ResourceType, DscV3ResourceTypeError};
pub use powershell_module::{PowerShellModule, PowerShellModules};
pub use powershell_module_name::{PowerShellModuleName, PowerShellModuleNameError};
pub use powershell_resource::{PowerShellResource, PowerShellResources};
pub use powershell_resource_name::{PowerShellResourceName, PowerShellResourceNameError};

/// References to desired state configuration (DSC) resources related to a package.
#[derive(Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DesiredStateConfiguration {
    /// DSC resources contained in PowerShell modules.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "PowerShell",
            skip_serializing_if = "PowerShellModules::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub powershell_modules: PowerShellModules,

    /// DSC resources contained in the package using the DSC v3 specification.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "DSCv3",
            skip_serializing_if = "DscV3::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub dsc_v3: DscV3,
}

/// Returns whether `part` matches `^\w+$`, where `\w` is only ASCII as in the manifest schema.
fn is_word(part: &str) -> bool {
    !part.is_empty()
        && part
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::DesiredStateConfiguration;
    use crate::{
        LanguageTag, Manifest, ManifestVersion, PackageIdentifier, PackageVersion, VersionManifest,
        installer::{Architecture, Installer, InstallerManifest},
        locale::{
            DefaultLocaleManifest, License, LocaleManifest, PackageName, Publisher,
            ShortDescription,
        },
    };

    const DSC: &str = indoc! {"
        PowerShell:
        - RepositoryUrl: https://www.powershellgallery.com/api/v2
          ModuleName: Example.Module
          Resources:
          - Name: ExampleResource
        DSCv3:
          Resources:
          - Type: Example.Package/Resource
    "};

    #[test]
    fn round_trip_dsc_metadata() {
        let dsc: DesiredStateConfiguration = serde_yaml::from_str(DSC).unwrap();
        assert_eq!(serde_yaml::to_string(&dsc).unwrap(), DSC);

        let manifest = InstallerManifest {
            package_identifier: "Example.Package".parse().unwrap(),
            package_version: "1.0.0".parse().unwrap(),
            desired_state_configuration: Some(dsc.clone()),
            installers: [Installer {
                desired_state_configuration: Some(dsc),
                ..Installer::new(
                    Architecture::X64,
                    "https://example.com/installer.exe".parse().unwrap(),
                    "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
                        .parse()
                        .unwrap(),
                )
            }]
            .into(),
            ..InstallerManifest::new("Contoso.App".parse().unwrap(), "1.0.0".parse().unwrap())
        };
        let yaml = serde_yaml::to_string(&manifest).unwrap();
        assert_eq!(
            serde_yaml::from_str::<InstallerManifest>(&yaml).unwrap(),
            manifest
        );
        assert!(yaml.contains("ManifestVersion: 1.28.0"));
    }

    #[rstest]
    #[case("{}")]
    #[case("PowerShell: []\nDSCv3:\n  Resources: []")]
    fn accepts_optional_and_empty_resources(#[case] yaml: &str) {
        let dsc: DesiredStateConfiguration = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(
            serde_yaml::from_str::<DesiredStateConfiguration>(
                &serde_yaml::to_string(&dsc).unwrap()
            )
            .unwrap(),
            dsc
        );
    }

    #[rstest]
    #[case("PowerShell:\n- ModuleName: Example.Module\n  Resources: []")]
    #[case("PowerShell:\n- RepositoryUrl: https://example.com\n  Resources: []")]
    #[case("PowerShell:\n- RepositoryUrl: https://example.com\n  ModuleName: Example.Module")]
    fn requires_module_fields_and_resource_lists(#[case] yaml: &str) {
        assert!(serde_yaml::from_str::<DesiredStateConfiguration>(yaml).is_err());
    }

    #[test]
    fn manifest_versions_and_schemas_match() {
        fn check<M: Manifest>(manifest: &M) {
            assert_eq!(manifest.manifest_version(), ManifestVersion::new(1, 28, 0));
            assert!(M::SCHEMA.ends_with(".1.28.0.schema.json"));
        }

        let identifier = PackageIdentifier::new("Contoso.App").unwrap();
        let version = PackageVersion::new("1.0.0").unwrap();
        let locale = LanguageTag::default();

        check(&InstallerManifest::new(identifier.clone(), version.clone()));
        check(&DefaultLocaleManifest::new(
            identifier.clone(),
            version.clone(),
            locale.clone(),
            Publisher::new("Contoso").unwrap(),
            PackageName::new("Contoso App").unwrap(),
            License::new("MIT").unwrap(),
            ShortDescription::new("An app by Contoso").unwrap(),
        ));
        check(&LocaleManifest::new(
            identifier.clone(),
            version.clone(),
            locale.clone(),
        ));
        check(&VersionManifest::new(identifier, version, locale));
    }
}

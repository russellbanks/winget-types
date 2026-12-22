#![expect(clippy::struct_excessive_bools)]

use alloc::string::String;

use enumset::EnumSet;
use itertools::Itertools;
use package_family_name::PackageFamilyName;

use super::{
    AppsAndFeaturesEntries, Authentication, Capabilities, Channel, Command, Dependencies,
    DesiredStateConfiguration, ElevationRequirement, FileExtension, InstallMode,
    InstallationMetadata, Installer, InstallerType, Markets, MinimumOsVersion,
    NestedInstallerFiles, NestedInstallerType, Platform, Protocol, ReleaseDate, RepairBehavior,
    ReturnCodes, Scope, Switches, UnsupportedArgument, UnsupportedOsArchitecture, UpgradeBehavior,
};
use crate::{
    BoundedSet, BoundedVec, LanguageTag, Manifest, ManifestType, ManifestVersion,
    PackageIdentifier, PackageVersion,
};

/// An installer manifest, which describes how to install a package version.
///
/// A value at the root of the manifest applies to every installer that doesn't set its own. Use
/// [`flatten`] to move the root values into the installers, and [`optimize`] to move the values
/// the installers share back to the root.
///
/// [`flatten`]: Self::flatten
/// [`optimize`]: Self::optimize
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct InstallerManifest {
    /// The unique identifier for a given package.
    ///
    /// This value is generally in the form of `Publisher.Package`. It is
    /// case-sensitive, and must match the folder structure under the partition
    /// directory in GitHub.
    pub package_identifier: PackageIdentifier,

    /// The version of the package.
    ///
    /// It is related to the specific release this manifests targets. In some
    /// cases you will see a perfectly formed [semantic version] number, and in
    /// other cases you might see something different. These may be date driven,
    /// or they might have other characters with some package specific meaning
    /// for example.
    ///
    /// The Windows Package Manager client uses this version to determine if an
    /// upgrade for a package is available. In some cases, packages may be
    /// released with a marketing driven version, and that causes trouble with
    /// the [`winget upgrade`] command.
    ///
    /// The current best practice is to use the value reported in Add / Remove
    /// Programs when this version of the package is installed. In some cases,
    /// packages do not report a version resulting in an upgrade loop or other
    /// unwanted behavior.
    ///
    /// [semantic version]: https://semver.org/
    /// [`winget upgrade`]: https://docs.microsoft.com/windows/package-manager/winget/upgrade
    pub package_version: PackageVersion,

    /// The distribution channel for a package.
    ///
    /// Examples may include "stable" or "beta".
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub channel: Option<Channel>,

    /// The locale for an installer not the package meta-data.
    ///
    /// Some installers are compiled with locale or language specific properties. If this key is
    /// present, it is used to represent the package locale for an installer.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "InstallerLocale",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub locale: Option<LanguageTag>,

    /// The Windows platform targeted by the installer.
    ///
    /// The Windows Package Manager currently supports "Windows.Desktop" and "Windows.Universal".
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "EnumSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub platform: EnumSet<Platform>,

    /// The minimum version of the Windows operating system supported by the package.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "MinimumOSVersion",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub minimum_os_version: Option<MinimumOsVersion>,

    /// The installer type for the package.
    ///
    /// The Windows Package Manager supports [MSIX], [MSI], and executable installers. Some well
    /// known formats ([Inno], [Nullsoft], [WiX], and [Burn]) provide standard sets of installer
    /// switches to provide different installer experiences. Portable packages are supported as of
    /// Windows Package Manager 1.3. Zip packages are supported as of Windows Package Manager 1.5.
    /// Fonts are supported as of Windows Package Manager 1.12.
    ///
    /// [MSIX]: https://docs.microsoft.com/windows/msix/overview
    /// [MSI]: https://docs.microsoft.com/windows/win32/msi/windows-installer-portal
    /// [Inno]: https://jrsoftware.org/isinfo.php
    /// [Nullsoft]: https://sourceforge.net/projects/nsis
    /// [WiX]: https://wixtoolset.org/
    /// [Burn]: https://wixtoolset.org/docs/v3/bundle/
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "InstallerType",
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub r#type: Option<InstallerType>,

    /// The installer type of the file within the archive which will be used as the installer.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub nested_installer_type: Option<NestedInstallerType>,

    /// A list of all the installers to be executed within an archive.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "BoundedSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub nested_installer_files: BoundedSet<NestedInstallerFiles, 1024>,

    /// The scope the package is installed under.
    ///
    /// The two configurations are [`user`] and [`machine`]. Some installers support only one of
    /// these scopes while others support both via arguments passed to the installer using
    /// [`Switches`].
    ///
    /// [`user`]: Scope::User
    /// [`machine`]: Scope::Machine
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub scope: Option<Scope>,

    /// The install modes supported by the installer.
    ///
    /// The Microsoft community package repository requires a package support "silent" and
    /// "silent with progress". The Windows Package Manager also supports "interactive" installers.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "EnumSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub install_modes: EnumSet<InstallMode>,

    /// The set of switches passed to installers.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "InstallerSwitches",
            skip_serializing_if = "Switches::is_empty",
            default
        )
    )]
    pub switches: Switches,

    /// Any status codes returned by the installer representing a success condition other than
    /// zero, and any other status codes with the response WinGet should give for them.
    #[cfg_attr(feature = "serde", serde(flatten))]
    pub return_codes: ReturnCodes,

    /// What the Windows Package Manager should do regarding the currently installed package during
    /// a package upgrade.
    ///
    /// If the package should be uninstalled first, the [`uninstallPrevious`] value should be
    /// specified. If the package should not be upgraded through `WinGet`, the [`deny`] value should
    /// be specified.
    ///
    /// [`uninstallPrevious`]: UpgradeBehavior::UninstallPrevious
    /// [`deny`]: UpgradeBehavior::Deny
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub upgrade_behavior: Option<UpgradeBehavior>,

    /// Any commands or aliases used to execute the package after it has been installed.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "BoundedSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub commands: BoundedSet<Command, 16>,

    /// Any protocols (i.e. URI schemes) supported by the package. For example: `["ftp", "ldap"]`.
    /// Entries shouldn't have trailing colons. The Windows Package Manager does not support any
    /// behavior related to protocols handled by a package.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "BoundedSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub protocols: BoundedSet<Protocol, 64>,

    /// Any file extensions supported by the package.
    ///
    /// For example: `["html", "jpg"]`. Entries shouldn't have leading dots. The Windows Package
    /// Manager does not support any behavior related to the file extensions supported by the
    /// package.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "BoundedSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub file_extensions: BoundedSet<FileExtension, 512>,

    /// Any dependencies required to install or run the package.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "Dependencies::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub dependencies: Dependencies,

    /// The [package family name] specified in an MSIX installer.
    ///
    /// This value is used to assist with matching packages from a source to the program installed
    /// in Windows via Add / Remove Programs for list, and upgrade behavior.
    ///
    /// [package family name]: https://learn.microsoft.com/windows/apps/desktop/modernize/package-identity-overview#package-family-name
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub package_family_name: Option<PackageFamilyName>,

    /// The [product code].
    ///
    /// This value is used to assist with matching packages from a source to the program installed
    /// in Windows via Add / Remove Programs for list, and upgrade behavior.
    ///
    /// [product code]: https://learn.microsoft.com/windows/win32/msi/product-codes
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub product_code: Option<String>,

    /// The capabilities and restricted capabilities provided by an MSIX package.
    ///
    /// More information is available for [App capability declarations].
    ///
    /// [App capability declarations]: https://docs.microsoft.com/windows/uwp/packaging/app-capability-declarations
    #[cfg_attr(feature = "serde", serde(flatten))]
    pub capabilities: Capabilities,

    /// Any markets a package may or may not be installed in.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub markets: Option<Markets>,

    /// The behavior associated with installers that abort the terminal.
    ///
    /// This most often occurs when a user is performing an upgrade of the running terminal.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "InstallerAbortsTerminal",
            skip_serializing_if = "core::ops::Not::not",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub aborts_terminal: bool,

    /// The release date for a package, in RFC 3339 / ISO 8601 format, i.e. "YYYY-MM-DD".
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub release_date: Option<ReleaseDate>,

    /// The requirement to have an install location specified.
    ///
    /// These installers are known to deploy files to the location the installer is executed in.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "core::ops::Not::not",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub install_location_required: bool,

    /// Identifies packages that upgrade themselves.
    ///
    /// By default, they are excluded from `winget upgrade --all`.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "core::ops::Not::not",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub require_explicit_upgrade: bool,

    /// Whether a warning message is displayed to the user prior to install or upgrade if the
    /// package is known to interfere with any running applications.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "core::ops::Not::not",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub display_install_warnings: bool,

    /// Any architectures a package is known not to be compatible with.
    ///
    /// Generally, this is associated with emulation modes.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "UnsupportedOSArchitectures",
            skip_serializing_if = "EnumSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub unsupported_os_architectures: EnumSet<UnsupportedOsArchitecture>,

    /// The list of Windows Package Manager Client arguments the installer does not support.
    ///
    /// Only the `--log` and `--location` arguments can be specified as unsupported arguments for an
    /// installer.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "EnumSet::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub unsupported_arguments: EnumSet<UnsupportedArgument>,

    /// The values reported by Windows Apps & Features.
    ///
    /// When a package is installed, entries are made into the Windows Registry.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "AppsAndFeaturesEntries::is_empty",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub apps_and_features_entries: AppsAndFeaturesEntries,

    /// The scope in which scope a package is required to be executed under.
    ///
    /// Some packages require user level execution while others require administrative level
    /// execution.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub elevation_requirement: Option<ElevationRequirement>,

    /// Allows for additional metadata to be used for deeper installation detection.
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "InstallationMetadata::is_empty", default)
    )]
    pub installation_metadata: InstallationMetadata,

    /// When true, this flag will prohibit the manifest from being downloaded for offline
    /// installation with the winget download command.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "core::ops::Not::not",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub download_command_prohibited: bool,

    /// This field controls what method is used to repair existing installations of packages.
    ///
    /// Specifying `modify` will use the `ModifyPath` string from the package's ARP data,
    /// `uninstaller` will use the Uninstall string from the package's ARP data, and `installer`
    /// will download and run the installer. In each case, the `Repair` value from
    /// `InstallerSwitches` will be added as an argument when invoking the command to repair the
    /// package.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub repair_behavior: Option<RepairBehavior>,

    /// This field controls the behavior of environment variables when installing portable packages
    /// from an archive (i.e. `zip`).
    ///
    /// Specifying `true` will add the install location directly to the `PATH` environment variable.
    /// Specifying `false` will use the default behavior of adding a symlink to the `links` folder,
    /// if supported, or adding the install location directly to `PATH` if symlinks are not
    /// supported.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "core::ops::Not::not",
            default,
            deserialize_with = "crate::utils::deserialize_null_as_default"
        )
    )]
    pub archive_binaries_depend_on_path: bool,

    /// The authentication needed to download or install the package from a private source.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub authentication: Option<Authentication>,

    /// DSC resources related to the package.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub desired_state_configuration: Option<DesiredStateConfiguration>,

    /// The installers of the package version, such as one for each architecture or scope.
    pub installers: BoundedVec<Installer, 1024>,

    /// The manifest type.
    ///
    /// Must have the value [`installer`]. The Microsoft community package repository validation
    /// pipelines also use this value to determine appropriate validation rules when evaluating this
    /// file.
    ///
    /// [`installer`]: ManifestType::Installer
    #[cfg_attr(feature = "serde", serde(default = "ManifestType::installer"))]
    pub manifest_type: ManifestType,

    /// The manifest syntax version.
    ///
    /// Must have the value `1.28.0`. The Microsoft community package repository validation
    /// pipelines also use this value to determine appropriate validation rules when evaluating this
    /// file.
    #[cfg_attr(feature = "serde", serde(default))]
    pub manifest_version: ManifestVersion,
}

impl InstallerManifest {
    /// Creates an installer manifest for a package version, with no installers and no root
    /// values.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::{
    ///     PackageIdentifier, PackageVersion,
    ///     installer::{Architecture, Installer, InstallerManifest},
    /// };
    ///
    /// let manifest = InstallerManifest {
    ///     installers: [Installer {
    ///         architecture: Architecture::X64,
    ///         ..Installer::default()
    ///     }].into(),
    ///     ..InstallerManifest::new(
    ///         PackageIdentifier::new("Contoso.App")?,
    ///         PackageVersion::new("1.2.3")?,
    ///     )
    /// };
    ///
    /// assert_eq!(manifest.package_identifier.as_str(), "Contoso.App");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn new(package_identifier: PackageIdentifier, package_version: PackageVersion) -> Self {
        Self {
            package_identifier,
            package_version,
            channel: None,
            locale: None,
            platform: EnumSet::empty(),
            minimum_os_version: None,
            r#type: None,
            nested_installer_type: None,
            nested_installer_files: BoundedSet::default(),
            scope: None,
            install_modes: EnumSet::empty(),
            switches: Switches::default(),
            return_codes: ReturnCodes::new(),
            upgrade_behavior: None,
            commands: BoundedSet::default(),
            protocols: BoundedSet::default(),
            file_extensions: BoundedSet::default(),
            dependencies: Dependencies::default(),
            package_family_name: None,
            product_code: None,
            capabilities: Capabilities::default(),
            markets: None,
            aborts_terminal: false,
            release_date: None,
            install_location_required: false,
            require_explicit_upgrade: false,
            display_install_warnings: false,
            unsupported_os_architectures: EnumSet::empty(),
            unsupported_arguments: EnumSet::empty(),
            apps_and_features_entries: AppsAndFeaturesEntries::default(),
            elevation_requirement: None,
            installation_metadata: InstallationMetadata::default(),
            download_command_prohibited: false,
            repair_behavior: None,
            archive_binaries_depend_on_path: false,
            authentication: None,
            desired_state_configuration: None,
            installers: BoundedVec::default(),
            manifest_type: ManifestType::Installer,
            manifest_version: ManifestVersion::default(),
        }
    }
}

impl Manifest for InstallerManifest {
    const SCHEMA: &'static str = "https://aka.ms/winget-manifest.installer.1.28.0.schema.json";

    const TYPE: ManifestType = ManifestType::Installer;

    fn package_identifier(&self) -> &PackageIdentifier {
        &self.package_identifier
    }

    fn package_version(&self) -> &PackageVersion {
        &self.package_version
    }

    fn manifest_version(&self) -> ManifestVersion {
        self.manifest_version
    }

    fn update_manifest_version(&mut self) {
        self.manifest_version.update();
    }
}

/// Calls `$callback` with every installer field that can also be set at the root of an
/// [`InstallerManifest`].
///
/// Fields are listed at the granularity WinGet inherits them at. An installer that sets one switch,
/// one list of return codes or one installation metadata value still inherits the others from the
/// root, but an installer that sets any dependency replaces all the root dependencies.
macro_rules! root_fields {
    ($callback:ident) => {
        $callback!(
            locale,
            platform,
            minimum_os_version,
            r#type,
            nested_installer_type,
            nested_installer_files,
            scope,
            install_modes,
            switches.silent,
            switches.silent_with_progress,
            switches.interactive,
            switches.install_location,
            switches.log,
            switches.upgrade,
            switches.custom,
            switches.repair,
            return_codes.success,
            return_codes.expected,
            upgrade_behavior,
            commands,
            protocols,
            file_extensions,
            dependencies,
            package_family_name,
            product_code,
            capabilities.unrestricted,
            capabilities.restricted,
            markets,
            aborts_terminal,
            release_date,
            install_location_required,
            require_explicit_upgrade,
            display_install_warnings,
            unsupported_os_architectures,
            unsupported_arguments,
            apps_and_features_entries,
            elevation_requirement,
            installation_metadata.default_install_location,
            installation_metadata.files,
            download_command_prohibited,
            repair_behavior,
            archive_binaries_depend_on_path,
            authentication,
            desired_state_configuration,
        )
    };
}

impl InstallerManifest {
    /// Moves the root values down to each installer that doesn't set its own, leaving the root
    /// values at their defaults. This is the reverse of [`optimize`].
    ///
    /// An installer field equal to its default inherits the root value, so the effective value of
    /// every installer is unchanged. Each installer can then be read, changed or replaced on its
    /// own, and [`optimize`] moves the values they share back to the root.
    ///
    /// A manifest without installers keeps its root values, as there's nowhere to move them to.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::{Architecture, Installer, InstallerManifest, Scope};
    ///
    /// let mut manifest = InstallerManifest {
    ///     scope: Some(Scope::Machine),
    ///     installers: [
    ///         Installer {
    ///             architecture: Architecture::X64,
    ///             ..Installer::default()
    ///         },
    ///         Installer {
    ///             architecture: Architecture::Arm64,
    ///             scope: Some(Scope::User),
    ///             ..Installer::default()
    ///         },
    ///     ].into(),
    ///     ..InstallerManifest::new("Contoso.App".parse()?, "1.2.3".parse()?)
    /// };
    ///
    /// manifest.flatten();
    ///
    /// assert_eq!(manifest.scope, None);
    /// assert_eq!(manifest.installers[0].scope, Some(Scope::Machine));
    /// assert_eq!(manifest.installers[1].scope, Some(Scope::User));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// [`optimize`]: Self::optimize
    pub fn flatten(&mut self) {
        if self.installers.is_empty() {
            return;
        }

        // A code can be in only one list, so a root code that an installer has in its other list
        // isn't inherited. The macro below then finds the root lists empty.
        let return_codes = core::mem::take(&mut self.return_codes);
        for installer in &mut self.installers {
            installer.return_codes =
                core::mem::take(&mut installer.return_codes).or(return_codes.clone());
        }

        // The misfiled restricted capabilities are part of the `Capabilities` list, so they're
        // inherited with it. Once an installer has all of its capabilities, they can move to its
        // restricted capabilities. The macro below then finds the root lists empty.
        let capabilities = core::mem::take(&mut self.capabilities);
        for installer in &mut self.installers {
            let mut own = installer.capabilities.or(capabilities);
            own.restricted |= core::mem::take(&mut own.misfiled);
            installer.capabilities = own;
        }

        macro_rules! flatten_keys {
            ($($($field:ident).+),* $(,)?) => {
                $(
                    {
                        let root = core::mem::take(&mut self.$($field).+);
                        if <_ as PartialEq>::ne(&root, &Default::default()) {
                            for installer in &mut self.installers {
                                if <_ as PartialEq>::eq(&installer.$($field).+, &Default::default()) {
                                    installer.$($field).+.clone_from(&root);
                                }
                            }
                        }
                    }
                )*
            };
        }

        root_fields!(flatten_keys);
    }

    /// Moves values that every installer shares up to the root of the manifest, and moves root
    /// values down to installers when the installers differ.
    ///
    /// The root values are first moved down with [`flatten`], so the effective value of every
    /// installer is unchanged.
    ///
    /// [`flatten`]: Self::flatten
    pub fn optimize(&mut self) {
        self.manifest_version = ManifestVersion::default();

        // Does nothing without installers, so the root values are kept
        self.flatten();

        macro_rules! hoist_keys {
            ($($($field:ident).+),* $(,)?) => {
                $(
                    if let Ok(shared) = self
                        .installers
                        .iter_mut()
                        .map(|installer| &mut installer.$($field).+)
                        .all_equal_value()
                        && <_ as PartialEq>::ne(shared, &Default::default())
                    {
                        self.$($field).+ = core::mem::take(shared);
                        for installer in &mut self.installers {
                            installer.$($field).+ = Default::default();
                        }
                    }
                )*
            };
        }

        root_fields!(hoist_keys);

        self.installers.sort_unstable();
        self.installers.dedup();
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use crate::{
        BoundedSet, BoundedVec, LanguageTag,
        installer::{
            Architecture, Dependencies, Installer, InstallerManifest, PackageDependency, Scope,
            Switches,
        },
    };

    fn new_manifest() -> InstallerManifest {
        InstallerManifest::new("Contoso.App".parse().unwrap(), "1.0.0".parse().unwrap())
    }

    #[test]
    fn optimize_pushes_down_root_value_when_installers_diverge() {
        let mut manifest = InstallerManifest {
            scope: Some(Scope::User),
            installers: [
                Installer {
                    architecture: Architecture::X86,
                    ..Installer::default()
                },
                Installer {
                    architecture: Architecture::X64,
                    scope: Some(Scope::Machine),
                    ..Installer::default()
                },
            ]
            .into(),
            ..new_manifest()
        };

        manifest.optimize();

        assert_eq!(manifest.scope, None);
        assert_eq!(
            manifest
                .installers
                .iter()
                .map(|installer| (installer.architecture, installer.scope))
                .collect::<Vec<_>>(),
            [
                (Architecture::X86, Some(Scope::User)),
                (Architecture::X64, Some(Scope::Machine))
            ]
        );
    }

    #[test]
    fn optimize_keeps_root_value_when_all_installers_inherit_it() {
        let mut manifest = InstallerManifest {
            scope: Some(Scope::User),
            installers: [
                Installer {
                    architecture: Architecture::X86,
                    ..Installer::default()
                },
                Installer {
                    architecture: Architecture::X64,
                    ..Installer::default()
                },
            ]
            .into(),
            ..new_manifest()
        };

        manifest.optimize();

        assert_eq!(manifest.scope, Some(Scope::User));
        assert!(
            manifest
                .installers
                .iter()
                .all(|installer| installer.scope.is_none())
        );
    }

    #[test]
    fn optimize_without_installers_keeps_root_values() {
        let mut manifest = InstallerManifest {
            scope: Some(Scope::Machine),
            ..new_manifest()
        };

        manifest.optimize();

        assert_eq!(manifest.scope, Some(Scope::Machine));
    }

    #[test]
    fn flatten_moves_root_values_into_installers_that_inherit_them() {
        let mut manifest = InstallerManifest {
            scope: Some(Scope::Machine),
            installers: [
                Installer {
                    architecture: Architecture::X64,
                    ..Installer::default()
                },
                Installer {
                    architecture: Architecture::Arm64,
                    scope: Some(Scope::User),
                    ..Installer::default()
                },
            ]
            .into(),
            ..new_manifest()
        };

        manifest.flatten();

        assert_eq!(manifest.scope, None);
        assert_eq!(manifest.installers[0].scope, Some(Scope::Machine));
        assert_eq!(manifest.installers[1].scope, Some(Scope::User));
    }

    #[test]
    fn flatten_inherits_each_switch_but_only_all_dependencies() {
        let mut manifest = InstallerManifest {
            switches: Switches {
                silent: "/S".parse().ok(),
                custom: "/ROOT".parse().ok(),
                ..Switches::default()
            },
            dependencies: Dependencies {
                windows_features: BoundedSet::from(["NetFx3".into()]),
                ..Dependencies::default()
            },
            installers: [Installer {
                switches: Switches {
                    custom: "/OWN".parse().ok(),
                    ..Switches::default()
                },
                dependencies: Dependencies {
                    windows_libraries: BoundedSet::from(["vcredist".into()]),
                    ..Dependencies::default()
                },
                ..Installer::default()
            }]
            .into(),
            ..new_manifest()
        };

        manifest.flatten();

        let installer = &manifest.installers[0];
        assert_eq!(
            installer.switches,
            Switches {
                silent: "/S".parse().ok(),
                custom: "/OWN".parse().ok(),
                ..Switches::default()
            }
        );
        // WinGet replaces the root dependencies with an installer's own, rather than per kind
        assert_eq!(
            installer.dependencies,
            Dependencies {
                windows_libraries: BoundedSet::from(["vcredist".into()]),
                ..Dependencies::default()
            }
        );
        assert!(manifest.switches.is_empty());
        assert_eq!(manifest.dependencies, Dependencies::default());
    }

    #[test]
    fn optimize_keeps_dependencies_that_differ_on_the_installers() {
        let dependencies = |package: &str| Dependencies {
            windows_features: BoundedSet::from(["NetFx3".into()]),
            packages: BoundedSet::from([PackageDependency::new(package.parse().unwrap())]),
            ..Dependencies::default()
        };
        let installers = BoundedVec::from([
            Installer {
                architecture: Architecture::X64,
                dependencies: dependencies("Microsoft.VCRedist.2015+.x64"),
                ..Installer::default()
            },
            Installer {
                architecture: Architecture::Arm64,
                dependencies: dependencies("Microsoft.VCRedist.2015+.arm64"),
                ..Installer::default()
            },
        ]);
        let mut manifest = InstallerManifest {
            installers: installers.clone(),
            ..new_manifest()
        };

        manifest.optimize();

        // Moving only `NetFx3` to the root would leave it out of both installers
        assert_eq!(manifest.dependencies, Dependencies::default());
        assert_eq!(manifest.installers, installers);
    }

    #[test]
    fn flatten_without_installers_keeps_root_values() {
        let mut manifest = InstallerManifest {
            scope: Some(Scope::Machine),
            ..new_manifest()
        };

        manifest.flatten();

        assert_eq!(manifest.scope, Some(Scope::Machine));
    }

    #[test]
    fn optimize_reverses_flatten() {
        let mut manifest = InstallerManifest {
            scope: Some(Scope::Machine),
            switches: Switches {
                custom: "/ALLUSERS".parse().ok(),
                ..Switches::default()
            },
            installers: [
                Installer {
                    architecture: Architecture::X86,
                    ..Installer::default()
                },
                Installer {
                    architecture: Architecture::X64,
                    ..Installer::default()
                },
            ]
            .into(),
            ..new_manifest()
        };
        manifest.optimize();
        let optimized = manifest.clone();

        manifest.flatten();
        manifest.optimize();

        assert_eq!(manifest, optimized);
    }

    #[test]
    fn optimize_duplicate_locale() {
        let mut manifest = InstallerManifest {
            installers: [
                Installer {
                    locale: Some("en-US".parse::<LanguageTag>().unwrap()),
                    architecture: Architecture::X86,
                    ..Installer::default()
                },
                Installer {
                    locale: Some("en-US".parse::<LanguageTag>().unwrap()),
                    architecture: Architecture::X64,
                    ..Installer::default()
                },
            ]
            .into(),
            ..new_manifest()
        };

        manifest.optimize();

        assert_eq!(
            manifest,
            InstallerManifest {
                locale: Some("en-US".parse::<LanguageTag>().unwrap()),
                installers: [
                    Installer {
                        architecture: Architecture::X86,
                        ..Installer::default()
                    },
                    Installer {
                        architecture: Architecture::X64,
                        ..Installer::default()
                    },
                ]
                .into(),
                ..new_manifest()
            }
        )
    }

    #[test]
    fn optimize_duplicate_switch() {
        let mut manifest = InstallerManifest {
            installers: [
                Installer {
                    architecture: Architecture::X86,
                    switches: Switches {
                        silent: "--silent".parse().ok(),
                        custom: "--custom".parse().ok(),
                        ..Switches::default()
                    },
                    ..Installer::default()
                },
                Installer {
                    architecture: Architecture::X64,
                    switches: Switches {
                        silent: "--silent".parse().ok(),
                        ..Switches::default()
                    },
                    ..Installer::default()
                },
            ]
            .into(),
            ..new_manifest()
        };

        manifest.optimize();

        assert_eq!(
            manifest,
            InstallerManifest {
                switches: Switches {
                    silent: "--silent".parse().ok(),
                    ..Switches::default()
                },
                installers: [
                    Installer {
                        architecture: Architecture::X86,
                        switches: Switches {
                            custom: "--custom".parse().ok(),
                            ..Switches::default()
                        },
                        ..Installer::default()
                    },
                    Installer {
                        architecture: Architecture::X64,
                        ..Installer::default()
                    },
                ]
                .into(),
                ..new_manifest()
            }
        )
    }

    #[test]
    fn optimize_moves_return_code_lists_separately() {
        use crate::installer::{
            ExpectedReturnCode, InstallerReturnCode, ReturnCodes, ReturnResponse,
        };

        let success = InstallerReturnCode::new(3010).unwrap();
        let expected = ExpectedReturnCode::new(
            InstallerReturnCode::new(1618).unwrap(),
            ReturnResponse::InstallInProgress,
        );

        // The root's success codes apply to both installers, but only the second installer has
        // expected return codes of its own.
        let mut manifest = InstallerManifest {
            return_codes: ReturnCodes::try_new([success], []).unwrap(),
            installers: [
                Installer {
                    architecture: Architecture::X86,
                    ..Installer::default()
                },
                Installer {
                    architecture: Architecture::X64,
                    return_codes: ReturnCodes::try_new([], [expected.clone()]).unwrap(),
                    ..Installer::default()
                },
            ]
            .into(),
            ..new_manifest()
        };

        manifest.optimize();

        assert_eq!(
            manifest.return_codes,
            ReturnCodes::try_new([success], []).unwrap()
        );
        assert_eq!(
            manifest
                .installers
                .iter()
                .map(|installer| installer.return_codes.clone())
                .collect::<Vec<_>>(),
            [
                ReturnCodes::new(),
                ReturnCodes::try_new([], [expected]).unwrap()
            ]
        );
    }

    #[test]
    fn flatten_keeps_each_return_code_unique() {
        use crate::installer::{
            ExpectedReturnCode, InstallerReturnCode, ReturnCodes, ReturnResponse,
        };

        let code = InstallerReturnCode::new(1618).unwrap();
        let own = ReturnCodes::try_new(
            [],
            [ExpectedReturnCode::new(
                code,
                ReturnResponse::InstallInProgress,
            )],
        )
        .unwrap();
        let mut manifest = InstallerManifest {
            return_codes: ReturnCodes::try_new([code], []).unwrap(),
            installers: [Installer {
                return_codes: own.clone(),
                ..Installer::default()
            }]
            .into(),
            ..new_manifest()
        };

        manifest.flatten();

        // The installer already has the code, so the root's success code isn't added
        assert_eq!(manifest.installers[0].return_codes, own);
    }

    fn installed_files() -> [crate::installer::InstalledFile; 1] {
        [crate::installer::InstalledFile::new("app.exe")]
    }

    #[test]
    fn flatten_inherits_each_installation_metadata_value() {
        use crate::{PathBuf, installer::InstallationMetadata};

        let location = PathBuf::from(r"%ProgramFiles%\App");
        let mut manifest = InstallerManifest {
            installation_metadata: InstallationMetadata::new(None::<PathBuf>, installed_files()),
            installers: [Installer {
                installation_metadata: InstallationMetadata::new_install_location(location.clone()),
                ..Installer::default()
            }]
            .into(),
            ..new_manifest()
        };

        manifest.flatten();

        // WinGet keeps the root's installed files for an installer that only sets its location
        assert_eq!(
            manifest.installers[0].installation_metadata,
            InstallationMetadata::new(location, installed_files())
        );
        assert!(manifest.installation_metadata.is_empty());
    }

    #[test]
    fn optimize_moves_shared_installed_files_to_the_root() {
        use crate::{PathBuf, installer::InstallationMetadata};

        let installer = |architecture, location: &str| Installer {
            architecture,
            installation_metadata: InstallationMetadata::new(
                PathBuf::from(location),
                installed_files(),
            ),
            ..Installer::default()
        };
        let mut manifest = InstallerManifest {
            installers: [
                installer(Architecture::X86, r"%ProgramFiles(x86)%\App"),
                installer(Architecture::X64, r"%ProgramFiles%\App"),
            ]
            .into(),
            ..new_manifest()
        };

        manifest.optimize();

        assert_eq!(
            manifest.installation_metadata,
            InstallationMetadata::new(None::<PathBuf>, installed_files())
        );
        assert_eq!(
            manifest.installers[0].installation_metadata,
            InstallationMetadata::new_install_location(PathBuf::from(r"%ProgramFiles(x86)%\App"))
        );
    }

    #[test]
    fn flatten_moves_misfiled_capabilities_after_inheriting_them() {
        use enumset::EnumSet;

        use crate::installer::{Capabilities, Capability, RestrictedCapability};

        // WinGet inherits each list on its own. The first installer's `Capabilities` list replaces
        // the root's, and the second's `RestrictedCapabilities` list replaces the root's.
        let mut manifest = InstallerManifest {
            capabilities: Capabilities {
                unrestricted: Capability::InternetClient.into(),
                misfiled: RestrictedCapability::UnvirtualizedResources.into(),
                restricted: RestrictedCapability::PackageManagement.into(),
            },
            installers: [
                Installer {
                    architecture: Architecture::X86,
                    capabilities: Capabilities {
                        misfiled: RestrictedCapability::RunFullTrust.into(),
                        ..Capabilities::default()
                    },
                    ..Installer::default()
                },
                Installer {
                    architecture: Architecture::X64,
                    capabilities: Capabilities {
                        restricted: RestrictedCapability::AllowElevation.into(),
                        ..Capabilities::default()
                    },
                    ..Installer::default()
                },
            ]
            .into(),
            ..new_manifest()
        };

        manifest.flatten();

        assert_eq!(manifest.capabilities, Capabilities::default());
        assert_eq!(
            manifest.installers[0].capabilities,
            Capabilities {
                restricted: RestrictedCapability::RunFullTrust
                    | RestrictedCapability::PackageManagement,
                ..Capabilities::default()
            }
        );
        assert_eq!(
            manifest.installers[1].capabilities,
            Capabilities {
                unrestricted: Capability::InternetClient.into(),
                misfiled: EnumSet::empty(),
                restricted: RestrictedCapability::UnvirtualizedResources
                    | RestrictedCapability::AllowElevation,
            }
        );
    }
}

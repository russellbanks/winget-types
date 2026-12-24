#![expect(clippy::struct_excessive_bools)]

use enumset::EnumSet;
use package_family_name::PackageFamilyName;

use super::{
    AppsAndFeaturesEntries, Architecture, Authentication, Capabilities, Command, Dependencies,
    DesiredStateConfiguration, ElevationRequirement, FileExtension, InstallMode,
    InstallationMetadata, InstallerManifest, InstallerType, Markets, MinimumOsVersion,
    NestedInstallerFiles, NestedInstallerType, Platform, Protocol, ReleaseDate, RepairBehavior,
    ReturnCodes, Scope, Switches, UnsupportedArgument, UnsupportedOsArchitecture, UpgradeBehavior,
};
use crate::{BoundedSet, BoundedString, LanguageTag, Sha256String, url::HttpUrl};

/// One installer of a package version, such as the one for a particular architecture.
///
/// A value that the installer doesn't set is inherited from the root of its
/// [`InstallerManifest`].
#[derive(Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct Installer {
    /// The locale for an installer *not* the package meta-data.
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

    /// The hardware architecture targeted by the installer.
    ///
    /// The Windows Package Manager will attempt to determine the best architecture to use. If
    /// emulation is available and the native hardware architecture does not have a supported
    /// installer, the emulated architecture may be used.
    pub architecture: Architecture,

    /// The installer type for the package.
    ///
    /// The Windows Package Manager supports [MSIX], [MSI], and executable
    /// installers. Some well known formats ([Inno], [Nullsoft], [WiX], and [Burn])
    /// provide standard sets of installer switches to provide different
    /// installer experiences. Portable packages are supported as of Windows
    /// Package Manager 1.3. Zip packages are supported as of Windows Package
    /// Manager 1.5.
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

    /// The installer type of the file within the archive which will be used as
    /// the installer.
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
    /// The two configurations are [`user`] and [`machine`]. Some installers
    /// support only one of these scopes while others support both via arguments
    /// passed to the installer using [`Switches`].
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

    /// The URL to download the installer.
    #[cfg_attr(feature = "serde", serde(rename = "InstallerUrl"))]
    pub url: HttpUrl,

    /// The SHA 256 hash for the installer. It is used to confirm the installer has not been
    /// modified. The Windows Package Manager will compare the hash in the manifest with the
    /// calculated hash of the installer after it has been downloaded.
    #[cfg_attr(feature = "serde", serde(rename = "InstallerSha256"))]
    pub sha256: Sha256String,

    /// The signature file (AppxSignature.p7x) inside an MSIX installer. It is used to provide
    /// streaming install for MSIX packages.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub signature_sha256: Option<Sha256String>,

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
    pub product_code: Option<BoundedString<255>>,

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

    /// This field controls the authentication for Entra ID secured private sources.
    ///
    /// Resource and scope information can be included if a specific resource is needed to download
    /// or install the package.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub authentication: Option<Authentication>,

    /// DSC resources related to the package.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub desired_state_configuration: Option<DesiredStateConfiguration>,
}

impl Installer {
    /// Creates an installer from the values that the manifest schema requires, with no other values
    /// set.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::{Architecture, Installer, Scope};
    ///
    /// let installer = Installer {
    ///     scope: Some(Scope::Machine),
    ///     ..Installer::new(
    ///         Architecture::X64,
    ///         "https://example.com/app-x64.msi".parse()?,
    ///         "DC0B8107F389781CE874597D4AD6470BEDD554C7F29A484C776A391591C374BD".parse()?,
    ///     )
    /// };
    ///
    /// assert_eq!(installer.architecture, Architecture::X64);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn new(architecture: Architecture, url: HttpUrl, sha256: Sha256String) -> Self {
        Self {
            locale: None,
            platform: EnumSet::empty(),
            minimum_os_version: None,
            architecture,
            r#type: None,
            nested_installer_type: None,
            nested_installer_files: BoundedSet::default(),
            scope: None,
            url,
            sha256,
            signature_sha256: None,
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
        }
    }

    /// Returns the nested installer type for a ZIP, or the installer type for any other installer.
    #[must_use]
    pub fn effective_installer_type(&self) -> Option<InstallerType> {
        if self.r#type == Some(InstallerType::Zip) {
            self.nested_installer_type.map(InstallerType::from)
        } else {
            self.r#type
        }
    }

    /// Returns the scope of this installer, or the scope at the root of `installer_manifest` if
    /// this installer doesn't set one.
    pub fn scope(&self, installer_manifest: &InstallerManifest) -> Option<Scope> {
        self.scope.or(installer_manifest.scope)
    }

    /// Merges two installers, taking each value that `self` doesn't set from `other`.
    ///
    /// A value equal to its default isn't set. Switches, return codes and installation metadata are
    /// merged per kind, as with [`Switches::or`], [`ReturnCodes::or`] and
    /// [`InstallationMetadata::or`], so a switch of `self` replaces the same switch of `other`
    /// rather than adding to it. Dependencies are taken as a whole, as WinGet does.
    ///
    /// The architecture, URL and hashes identify the installer, so they're always kept from
    /// `self`.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::{Architecture, Installer, Scope, Switches};
    ///
    /// let url = "https://example.com/app.exe".parse()?;
    /// let sha256 = "DC0B8107F389781CE874597D4AD6470BEDD554C7F29A484C776A391591C374BD".parse()?;
    /// let new_installer = Installer::new(Architecture::X64, url, sha256);
    ///
    /// let installer = Installer {
    ///     switches: Switches {
    ///         custom: "/OWN".parse().ok(),
    ///         ..Switches::default()
    ///     },
    ///     ..new_installer.clone()
    /// };
    /// let other = Installer {
    ///     scope: Some(Scope::Machine),
    ///     switches: Switches {
    ///         silent: "/S".parse().ok(),
    ///         custom: "/OTHER".parse().ok(),
    ///         ..Switches::default()
    ///     },
    ///     ..new_installer
    /// };
    ///
    /// let merged = installer.merge_with(other);
    ///
    /// assert_eq!(merged.scope, Some(Scope::Machine));
    /// assert_eq!(merged.switches.silent.map(|switch| switch.to_string()).as_deref(), Some("/S"));
    /// assert_eq!(merged.switches.custom.map(|switch| switch.to_string()).as_deref(), Some("/OWN"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn merge_with(self, other: Self) -> Self {
        fn or<T: Default + PartialEq>(value: T, other: T) -> T {
            if value == T::default() { other } else { value }
        }

        // Destructured without `..` so that a new field has to be merged here
        let Self {
            locale,
            platform,
            minimum_os_version,
            architecture: _,
            r#type,
            nested_installer_type,
            nested_installer_files,
            scope,
            url: _,
            sha256: _,
            signature_sha256: _,
            install_modes,
            switches,
            return_codes,
            upgrade_behavior,
            commands,
            protocols,
            file_extensions,
            dependencies,
            package_family_name,
            product_code,
            capabilities,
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
            installation_metadata,
            download_command_prohibited,
            repair_behavior,
            archive_binaries_depend_on_path,
            authentication,
            desired_state_configuration,
        } = other;

        Self {
            locale: or(self.locale, locale),
            platform: or(self.platform, platform),
            minimum_os_version: or(self.minimum_os_version, minimum_os_version),
            architecture: self.architecture,
            r#type: or(self.r#type, r#type),
            nested_installer_type: or(self.nested_installer_type, nested_installer_type),
            nested_installer_files: or(self.nested_installer_files, nested_installer_files),
            scope: or(self.scope, scope),
            url: self.url,
            sha256: self.sha256,
            signature_sha256: self.signature_sha256,
            install_modes: or(self.install_modes, install_modes),
            switches: self.switches.or(switches),
            return_codes: self.return_codes.or(return_codes),
            upgrade_behavior: or(self.upgrade_behavior, upgrade_behavior),
            commands: or(self.commands, commands),
            protocols: or(self.protocols, protocols),
            file_extensions: or(self.file_extensions, file_extensions),
            dependencies: or(self.dependencies, dependencies),
            package_family_name: or(self.package_family_name, package_family_name),
            product_code: or(self.product_code, product_code),
            capabilities: self.capabilities.or(capabilities),
            markets: or(self.markets, markets),
            aborts_terminal: or(self.aborts_terminal, aborts_terminal),
            release_date: or(self.release_date, release_date),
            install_location_required: or(
                self.install_location_required,
                install_location_required,
            ),
            require_explicit_upgrade: or(self.require_explicit_upgrade, require_explicit_upgrade),
            display_install_warnings: or(self.display_install_warnings, display_install_warnings),
            unsupported_os_architectures: or(
                self.unsupported_os_architectures,
                unsupported_os_architectures,
            ),
            unsupported_arguments: or(self.unsupported_arguments, unsupported_arguments),
            apps_and_features_entries: or(
                self.apps_and_features_entries,
                apps_and_features_entries,
            ),
            elevation_requirement: or(self.elevation_requirement, elevation_requirement),
            installation_metadata: self.installation_metadata.or(installation_metadata),
            download_command_prohibited: or(
                self.download_command_prohibited,
                download_command_prohibited,
            ),
            repair_behavior: or(self.repair_behavior, repair_behavior),
            archive_binaries_depend_on_path: or(
                self.archive_binaries_depend_on_path,
                archive_binaries_depend_on_path,
            ),
            authentication: or(self.authentication, authentication),
            desired_state_configuration: or(
                self.desired_state_configuration,
                desired_state_configuration,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        BoundedPath, BoundedSet,
        installer::{
            Architecture, Dependencies, ExpectedReturnCode, InstallationMetadata, InstalledFile,
            Installer, InstallerReturnCode, ReturnCodes, ReturnResponse,
        },
    };

    fn new_installer(architecture: Architecture) -> Installer {
        Installer::new(
            architecture,
            "https://example.com/app.exe".parse().unwrap(),
            "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
                .parse()
                .unwrap(),
        )
    }

    #[test]
    fn merge_with_keeps_own_dependencies_and_unique_return_codes() {
        let code = InstallerReturnCode::new(1618).unwrap();
        let installer = Installer {
            return_codes: ReturnCodes::try_new(
                [],
                [ExpectedReturnCode::new(
                    code,
                    ReturnResponse::InstallInProgress,
                )],
            )
            .unwrap(),
            dependencies: Dependencies {
                windows_libraries: BoundedSet::from(["own".parse().unwrap()]),
                ..Dependencies::default()
            },
            ..new_installer(Architecture::X64)
        };
        let other = Installer {
            return_codes: ReturnCodes::try_new([code], []).unwrap(),
            dependencies: Dependencies {
                windows_features: BoundedSet::from(["NetFx3".parse().unwrap()]),
                windows_libraries: BoundedSet::from(["other".parse().unwrap()]),
                ..Dependencies::default()
            },
            ..new_installer(Architecture::Arm64)
        };

        let merged = installer.clone().merge_with(other);

        assert_eq!(merged.architecture, Architecture::X64);
        // The code is already an expected return code, so it isn't also a success code
        assert_eq!(merged.return_codes, installer.return_codes);
        assert_eq!(merged.dependencies, installer.dependencies);
    }

    #[test]
    fn merge_with_takes_each_installation_metadata_value() {
        let installed_files = || [InstalledFile::new("app.exe".parse().unwrap())];

        let location = BoundedPath::<2048>::new(r"%ProgramFiles%\App").unwrap();
        let installer = Installer {
            installation_metadata: InstallationMetadata::new_install_location(location.clone()),
            ..new_installer(Architecture::X64)
        };
        let other = Installer {
            installation_metadata: InstallationMetadata::new(
                BoundedPath::<2048>::new(r"%LocalAppData%\App").unwrap(),
                installed_files(),
            ),
            ..new_installer(Architecture::X64)
        };

        let merged = installer.merge_with(other);

        assert_eq!(
            merged.installation_metadata,
            InstallationMetadata::new(location, installed_files())
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn new_sets_only_the_required_values() {
        const YAML: &str = indoc::indoc! {"
            Architecture: x64
            InstallerUrl: https://example.com/app.exe
            InstallerSha256: BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD
        "};

        let installer = Installer::new(
            Architecture::X64,
            "https://example.com/app.exe".parse().unwrap(),
            "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
                .parse()
                .unwrap(),
        );

        assert_eq!(serde_yaml::to_string(&installer).unwrap(), YAML);
        assert_eq!(serde_yaml::from_str::<Installer>(YAML).unwrap(), installer);
    }
}

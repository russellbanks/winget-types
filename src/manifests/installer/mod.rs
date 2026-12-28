mod apps_and_features_entries;
mod architecture;
/// Authentication for packages from private sources.
pub mod authentication;
mod capability;
mod channel;
mod command;
mod dependencies;
mod desired_state_configuration;
mod elevation_requirement;
mod expected_return_code;
mod file_extension;
mod install_mode;
mod installation_metadata;
#[expect(clippy::module_inception)]
mod installer;
mod installer_return_code;
mod installer_type;
mod manifest;
mod market;
mod minimum_os_version;
mod nested;
mod platform;
mod protocol;
mod release_date;
mod repair_behavior;
mod return_codes;
mod return_response;
mod scope;
/// The switches that WinGet passes to an installer.
pub mod switches;
mod unsupported_argument;
mod unsupported_os_architecture;
mod upgrade_behavior;

pub use apps_and_features_entries::{
    AppsAndFeaturesEntries, AppsAndFeaturesEntry, AppsAndFeaturesPublisher, DisplayName,
    DisplayVersion, DisplayVersionError, ProductCode, UpgradeCode,
};
pub use architecture::{Architecture, ParseArchitectureError};
pub use authentication::Authentication;
pub use capability::{Capabilities, Capability, ParseCapabilityError, RestrictedCapability};
pub use channel::{Channel, ChannelError};
pub use command::{Command, CommandError, Commands};
pub use dependencies::{
    Dependencies, ExternalDependencies, ExternalDependency, PackageDependencies, PackageDependency,
    WindowsFeature, WindowsFeatures, WindowsLibraries, WindowsLibrary,
};
pub use desired_state_configuration::{
    DesiredStateConfiguration, DscV3, DscV3Resource, DscV3ResourceType, DscV3ResourceTypeError,
    DscV3Resources, PowerShellModule, PowerShellModuleName, PowerShellModuleNameError,
    PowerShellModules, PowerShellResource, PowerShellResourceName, PowerShellResourceNameError,
    PowerShellResources,
};
pub use elevation_requirement::ElevationRequirement;
pub use expected_return_code::ExpectedReturnCode;
pub use file_extension::{FileExtension, FileExtensionError, FileExtensions};
pub use install_mode::InstallMode;
pub use installation_metadata::{
    DefaultInstallLocation, InstallationMetadata, InstalledFile, InstalledFileDisplayName,
    InstalledFilePath, InstalledFileType, InstalledFiles, InvocationParameter,
};
pub use installer::{Installer, Installers};
pub use installer_return_code::{InstallerReturnCode, InstallerSuccessCode};
pub use installer_type::{InstallerType, ParseInstallerTypeError, TryFromInstallerTypeError};
pub use manifest::InstallerManifest;
pub use market::{Market, MarketError, MarketSet, Markets, MarketsError};
pub use minimum_os_version::{MinimumOsVersion, MinimumOsVersionError};
pub use nested::{
    PortableCommandAlias, PortableCommandAliasError,
    installer_file::{NestedInstallerFile, NestedInstallerFilePath, NestedInstallerFiles},
    installer_type::NestedInstallerType,
};
pub use package_family_name::PackageFamilyName;
pub use platform::{ParsePlatformError, Platform};
pub use protocol::{Protocol, ProtocolError, Protocols};
pub use release_date::{ReleaseDate, ReleaseDateError};
pub use repair_behavior::RepairBehavior;
pub use return_codes::{DuplicateReturnCodeError, ReturnCodes, ReturnCodesError};
pub use return_response::ReturnResponse;
pub use scope::{ParseScopeError, Scope};
pub use switches::Switches;
pub use unsupported_argument::UnsupportedArgument;
pub use unsupported_os_architecture::UnsupportedOsArchitecture;
pub use upgrade_behavior::{ParseUpgradeBehaviorError, UpgradeBehavior};

/// The file extensions of the installers that WinGet supports.
pub const VALID_FILE_EXTENSIONS: [&str; 12] = [
    "msix",
    "msi",
    "appx",
    "exe",
    "zip",
    "msixbundle",
    "appxbundle",
    "otf",
    "ttf",
    "fnt",
    "ttc",
    "otc",
];

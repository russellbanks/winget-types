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
    AppsAndFeaturesEntries, AppsAndFeaturesEntry, DisplayVersion, DisplayVersionError,
};
pub use architecture::{Architecture, ParseArchitectureError};
pub use authentication::Authentication;
pub use capability::{Capabilities, Capability, ParseCapabilityError, RestrictedCapability};
pub use channel::{Channel, ChannelError};
pub use command::{Command, CommandError};
pub use dependencies::{Dependencies, PackageDependency};
pub use desired_state_configuration::{
    DesiredStateConfiguration, DscV3, DscV3Resource, DscV3ResourceType, DscV3ResourceTypeError,
    PowerShellModule, PowerShellModuleName, PowerShellModuleNameError, PowerShellResource,
    PowerShellResourceName, PowerShellResourceNameError,
};
pub use elevation_requirement::ElevationRequirement;
pub use expected_return_code::ExpectedReturnCode;
pub use file_extension::{FileExtension, FileExtensionError};
pub use install_mode::InstallMode;
pub use installation_metadata::{InstallationMetadata, InstalledFile, InstalledFileType};
pub use installer::Installer;
pub use installer_return_code::{InstallerReturnCode, InstallerSuccessCode};
pub use installer_type::{InstallerType, ParseInstallerTypeError};
pub use manifest::InstallerManifest;
pub use market::{Market, MarketError, Markets, MarketsError};
pub use minimum_os_version::{MinimumOsVersion, MinimumOsVersionError};
pub use nested::{
    PortableCommandAlias, PortableCommandAliasError, installer_files::NestedInstallerFiles,
    installer_type::NestedInstallerType,
};
pub use package_family_name::PackageFamilyName;
pub use platform::{ParsePlatformError, Platform};
pub use protocol::{Protocol, ProtocolError};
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

//! Checks that each enum is displayed as it's written in a manifest, rather than as a label for
//! people, so the text can be written to a manifest or looked up in the manifest schema.

#![cfg(feature = "serde")]

use std::fmt::{Debug, Display};

use rstest::rstest;
use serde::de::DeserializeOwned;
use winget_types::{
    ManifestType,
    installer::{
        ElevationRequirement, InstallMode, RepairBehavior, ReturnResponse, UpgradeBehavior,
    },
    locale::IconTheme,
};

#[rstest]
#[case(InstallMode::Interactive, "interactive")]
#[case(InstallMode::Silent, "silent")]
#[case(InstallMode::SilentWithProgress, "silentWithProgress")]
#[case(UpgradeBehavior::Install, "install")]
#[case(UpgradeBehavior::UninstallPrevious, "uninstallPrevious")]
#[case(UpgradeBehavior::Deny, "deny")]
#[case(RepairBehavior::Modify, "modify")]
#[case(RepairBehavior::Uninstaller, "uninstaller")]
#[case(RepairBehavior::Installer, "installer")]
#[case(ElevationRequirement::ElevationRequired, "elevationRequired")]
#[case(ElevationRequirement::ElevationProhibited, "elevationProhibited")]
#[case(ElevationRequirement::ElevatesSelf, "elevatesSelf")]
#[case(ReturnResponse::PackageInUse, "packageInUse")]
#[case(ReturnResponse::PackageInUseByApplication, "packageInUseByApplication")]
#[case(ReturnResponse::InstallInProgress, "installInProgress")]
#[case(ReturnResponse::FileInUse, "fileInUse")]
#[case(ReturnResponse::MissingDependency, "missingDependency")]
#[case(ReturnResponse::DiskFull, "diskFull")]
#[case(ReturnResponse::InsufficientMemory, "insufficientMemory")]
#[case(ReturnResponse::InvalidParameter, "invalidParameter")]
#[case(ReturnResponse::NoNetwork, "noNetwork")]
#[case(ReturnResponse::ContactSupport, "contactSupport")]
#[case(ReturnResponse::RebootRequiredToFinish, "rebootRequiredToFinish")]
#[case(ReturnResponse::RebootRequiredForInstall, "rebootRequiredForInstall")]
#[case(ReturnResponse::RebootInitiated, "rebootInitiated")]
#[case(ReturnResponse::CancelledByUser, "cancelledByUser")]
#[case(ReturnResponse::AlreadyInstalled, "alreadyInstalled")]
#[case(ReturnResponse::Downgrade, "downgrade")]
#[case(ReturnResponse::BlockedByPolicy, "blockedByPolicy")]
#[case(ReturnResponse::SystemNotSupported, "systemNotSupported")]
#[case(ReturnResponse::Custom, "custom")]
#[case(ManifestType::Installer, "installer")]
#[case(ManifestType::DefaultLocale, "defaultLocale")]
#[case(ManifestType::Locale, "locale")]
#[case(ManifestType::Version, "version")]
#[case(IconTheme::Default, "default")]
#[case(IconTheme::Light, "light")]
#[case(IconTheme::Dark, "dark")]
#[case(IconTheme::HighContrast, "highContrast")]
fn displayed_as_in_a_manifest<T>(#[case] value: T, #[case] name: &str)
where
    T: Debug + DeserializeOwned + Display + PartialEq,
{
    // The name is checked too, so a mistake in this list can't pass
    assert_eq!(serde_yaml::from_str::<T>(name).unwrap(), value);
    assert_eq!(value.to_string(), name);
}

#[rstest]
#[case("install", UpgradeBehavior::Install)]
#[case("uninstallPrevious", UpgradeBehavior::UninstallPrevious)]
#[case("deny", UpgradeBehavior::Deny)]
fn upgrade_behavior_parses_manifest_name(#[case] name: &str, #[case] expected: UpgradeBehavior) {
    assert_eq!(name.parse(), Ok(expected));
}

/// The names are case-sensitive in a manifest, as they are for the other enums.
#[rstest]
#[case("Install")]
#[case("UninstallPrevious")]
#[case("Deny")]
#[case("")]
fn upgrade_behavior_rejects_other_names(#[case] name: &str) {
    assert!(name.parse::<UpgradeBehavior>().is_err());
}

#[test]
fn upgrade_behavior_error_lists_manifest_names() {
    assert_eq!(
        "reinstall"
            .parse::<UpgradeBehavior>()
            .unwrap_err()
            .to_string(),
        "upgrade behavior must be `install`, `uninstallPrevious` or `deny`"
    );
}

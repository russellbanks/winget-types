use super::switch::InstallerSwitch;

/// Switches added to the other switches when the package is upgraded.
pub type UpgradeSwitch = InstallerSwitch<512>;

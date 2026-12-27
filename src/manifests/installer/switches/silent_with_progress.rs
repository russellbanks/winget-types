use super::switch::InstallerSwitch;

/// Switches passed to the installer for a silent install that shows its progress.
pub type SilentWithProgressSwitch = InstallerSwitch<512>;

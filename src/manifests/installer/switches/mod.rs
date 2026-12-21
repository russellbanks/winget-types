mod custom;
mod install_location;
mod interactive;
mod log;
mod repair;
mod silent;
mod silent_with_progress;
mod switch;
mod upgrade;

pub use super::switches::{
    custom::CustomSwitch,
    install_location::InstallLocationSwitch,
    interactive::InteractiveSwitch,
    log::LogSwitch,
    repair::RepairSwitch,
    silent::SilentSwitch,
    silent_with_progress::SilentWithProgressSwitch,
    switch::{InstallerSwitch, Iter, SwitchError},
    upgrade::UpgradeSwitch,
};

/// The switches that WinGet passes to an installer, for each kind of install.
#[derive(Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub struct Switches {
    /// Switches passed to the installer to provide a silent install experience.
    ///
    /// These would be used when the command `winget install <package> --silent` is executed.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub silent: Option<SilentSwitch>,

    /// Switches passed to the installer to provide a silent with progress install experience.
    ///
    /// This is intended to allow a progress indication to the user, and the indication may come
    /// from an installer UI dialogue, but it must not require user interaction to complete. The
    /// Windows Package Manager currently defaults to this install experience.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub silent_with_progress: Option<SilentWithProgressSwitch>,

    /// Switches passed to the installer to provide an interactive install experience.
    ///
    /// This is intended to allow a user to interact with the installer. These would be used when
    /// the command `winget install <package> --interactive` is executed.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub interactive: Option<InteractiveSwitch>,

    /// The path to install the package if the installer supports installing the package in a user
    /// configurable location.
    ///
    /// The `<INSTALLPATH>` token can be included in the switch value so the Windows Package Manager
    /// will replace the token with user provided path.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub install_location: Option<InstallLocationSwitch>,

    /// The path logs will be directed to if the installer supports specifying the log path in a
    /// user configurable location.
    ///
    /// The `<LOGPATH>` token can be included in the switch value so the Windows Package Manager
    /// will replace the token with user provided path.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub log: Option<LogSwitch>,

    /// The switches to be passed to the installer during an upgrade. This will happen only if the
    /// upgrade behavior is "install".
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub upgrade: Option<UpgradeSwitch>,

    /// Any switches the Windows Package Manager will pass to the installer in addition to `Silent`,
    /// `SilentWithProgress`, and `Interactive`.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub custom: Option<CustomSwitch>,

    /// The switches to be passed during the repair of an existing installation.
    ///
    /// This will be passed to the installer, `ModifyPath` ARP command, or Uninstaller ARP command
    /// depending on the `RepairBehavior` specified in the manifest.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            deserialize_with = "crate::utils::deserialize_empty_as_none",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub repair: Option<RepairSwitch>,
}

impl Switches {
    /// Returns these switches, with each switch that isn't set taken from `fallback`.
    ///
    /// This is how an installer's switches combine with the switches at the root of a manifest:
    /// a switch the installer sets replaces the root's switch of the same kind, rather than adding
    /// to it.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::Switches;
    ///
    /// let installer = Switches {
    ///     custom: "/OWN".parse().ok(),
    ///     ..Switches::default()
    /// };
    /// let root = Switches {
    ///     silent: "/S".parse().ok(),
    ///     custom: "/ROOT".parse().ok(),
    ///     ..Switches::default()
    /// };
    ///
    /// let switches = installer.or(root);
    ///
    /// assert_eq!(switches.silent.map(|switch| switch.to_string()).as_deref(), Some("/S"));
    /// assert_eq!(switches.custom.map(|switch| switch.to_string()).as_deref(), Some("/OWN"));
    /// ```
    #[must_use]
    pub fn or(self, fallback: Self) -> Self {
        Self {
            silent: self.silent.or(fallback.silent),
            silent_with_progress: self.silent_with_progress.or(fallback.silent_with_progress),
            interactive: self.interactive.or(fallback.interactive),
            install_location: self.install_location.or(fallback.install_location),
            log: self.log.or(fallback.log),
            upgrade: self.upgrade.or(fallback.upgrade),
            custom: self.custom.or(fallback.custom),
            repair: self.repair.or(fallback.repair),
        }
    }

    /// Returns `true` if no switches are present.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::Switches;
    ///
    /// let mut switches = Switches::default();
    /// assert!(switches.is_empty());
    ///
    /// switches.silent = "--silent".parse().ok();
    /// assert!(!switches.is_empty());
    /// ```
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.silent.is_none()
            && self.silent_with_progress.is_none()
            && self.interactive.is_none()
            && self.install_location.is_none()
            && self.log.is_none()
            && self.upgrade.is_none()
            && self.custom.is_none()
            && self.repair.is_none()
    }
}

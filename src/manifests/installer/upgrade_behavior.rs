use core::{fmt, str::FromStr};

use thiserror::Error;

/// What WinGet does with the installed version of a package when it upgrades it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub enum UpgradeBehavior {
    Install,
    UninstallPrevious,
    Deny,
}

const INSTALL: &str = "install";
const UNINSTALL_PREVIOUS: &str = "uninstallPrevious";
const DENY: &str = "deny";

impl UpgradeBehavior {
    /// Returns the upgrade behavior as it's written in a manifest, such as `uninstallPrevious`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Install => INSTALL,
            Self::UninstallPrevious => UNINSTALL_PREVIOUS,
            Self::Deny => DENY,
        }
    }
}

impl fmt::Display for UpgradeBehavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The error returned when a value isn't a valid [`UpgradeBehavior`].
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[error("upgrade behavior must be `{INSTALL}`, `{UNINSTALL_PREVIOUS}` or `{DENY}`")]
#[non_exhaustive]
pub struct ParseUpgradeBehaviorError;

impl FromStr for UpgradeBehavior {
    type Err = ParseUpgradeBehaviorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            INSTALL => Ok(Self::Install),
            UNINSTALL_PREVIOUS => Ok(Self::UninstallPrevious),
            DENY => Ok(Self::Deny),
            _ => Err(ParseUpgradeBehaviorError),
        }
    }
}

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

const INSTALL: &str = "Install";
const UNINSTALL_PREVIOUS: &str = "UninstallPrevious";
const DENY: &str = "Deny";

impl fmt::Display for UpgradeBehavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Install => f.write_str(INSTALL),
            Self::UninstallPrevious => f.write_str(UNINSTALL_PREVIOUS),
            Self::Deny => f.write_str(DENY),
        }
    }
}

/// The error returned when a value isn't a valid [`UpgradeBehavior`].
#[derive(Error, Debug, Eq, PartialEq)]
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

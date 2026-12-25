use core::fmt;

/// How WinGet repairs an installed package.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[non_exhaustive]
pub enum RepairBehavior {
    Modify,
    Uninstaller,
    Installer,
}

impl RepairBehavior {
    /// Returns the repair behavior as it's written in a manifest, such as `uninstaller`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Modify => "modify",
            Self::Uninstaller => "uninstaller",
            Self::Installer => "installer",
        }
    }
}

impl fmt::Display for RepairBehavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

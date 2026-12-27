use core::{
    fmt,
    ops::{Deref, DerefMut},
    str::FromStr,
};

use super::switch::{InstallerSwitch, Iter, SwitchError};

/// Switches that WinGet always passes to the installer, whatever the install mode.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CustomSwitch(InstallerSwitch<2048>);

impl CustomSwitch {
    /// Returns the `/ALLUSERS` switch.
    #[must_use]
    pub fn all_users() -> Self {
        "/ALLUSERS".parse().unwrap_or_else(|_| unreachable!())
    }

    /// Returns the `/CURRENTUSER` switch.
    #[must_use]
    pub fn current_user() -> Self {
        "/CURRENTUSER".parse().unwrap_or_else(|_| unreachable!())
    }

    /// Returns an iterator over the arguments of this switch.
    #[must_use]
    #[inline]
    pub fn iter(&self) -> Iter<'_> {
        self.0.iter()
    }
}

impl Deref for CustomSwitch {
    type Target = InstallerSwitch<2048>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for CustomSwitch {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl fmt::Display for CustomSwitch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for CustomSwitch {
    type Err = SwitchError<2048>;

    #[inline]
    fn from_str(src: &str) -> Result<Self, Self::Err> {
        InstallerSwitch::<2048>::from_str(src).map(Self)
    }
}

impl<'switch> IntoIterator for &'switch CustomSwitch {
    type Item = &'switch str;

    type IntoIter = Iter<'switch>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

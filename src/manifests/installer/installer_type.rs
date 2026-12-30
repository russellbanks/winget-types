use core::{fmt, str::FromStr};

use thiserror::Error;

use super::nested::installer_type::NestedInstallerType;

/// The technology an installer is built with, such as MSI or Inno Setup.
///
/// WinGet passes known switches to some installer types, such as Inno Setup, so a manifest
/// doesn't have to set them.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[non_exhaustive]
pub enum InstallerType {
    Msix,
    Msi,
    Appx,
    Exe,
    Inno,
    Nullsoft,
    Wix,
    Burn,
    Pwa,
    Zip,
    Portable,
    Font,
}

impl InstallerType {
    /// Returns the installer type as it's written in a manifest, such as `msi`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Msix => "msix",
            Self::Msi => "msi",
            Self::Appx => "appx",
            Self::Exe => "exe",
            Self::Inno => "inno",
            Self::Nullsoft => "nullsoft",
            Self::Wix => "wix",
            Self::Burn => "burn",
            Self::Pwa => "pwa",
            Self::Zip => "zip",
            Self::Portable => "portable",
            Self::Font => "font",
        }
    }

    /// Returns whether WinGet expects this type to add an Apps & Features entry, which it finds by
    /// its product code.
    pub(super) const fn uses_apps_and_features_entries(self) -> bool {
        match self {
            Self::Msi
            | Self::Exe
            | Self::Inno
            | Self::Nullsoft
            | Self::Wix
            | Self::Burn
            | Self::Portable => true,
            Self::Msix | Self::Appx | Self::Pwa | Self::Zip | Self::Font => false,
        }
    }

    /// Returns whether WinGet finds a package installed with this type by its package family name.
    pub(super) const fn uses_package_family_name(self) -> bool {
        matches!(self, Self::Msix | Self::Appx)
    }
}

impl AsRef<str> for InstallerType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// The error returned when an [`InstallerType`] isn't a valid [`NestedInstallerType`].
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[error("nested installer type must not be `zip` or `pwa`")]
#[non_exhaustive]
pub struct TryFromInstallerTypeError;

impl TryFrom<InstallerType> for NestedInstallerType {
    type Error = TryFromInstallerTypeError;

    fn try_from(value: InstallerType) -> Result<Self, Self::Error> {
        match value {
            InstallerType::Msix => Ok(Self::Msix),
            InstallerType::Msi => Ok(Self::Msi),
            InstallerType::Appx => Ok(Self::Appx),
            InstallerType::Exe => Ok(Self::Exe),
            InstallerType::Inno => Ok(Self::Inno),
            InstallerType::Nullsoft => Ok(Self::Nullsoft),
            InstallerType::Wix => Ok(Self::Wix),
            InstallerType::Burn => Ok(Self::Burn),
            InstallerType::Portable => Ok(Self::Portable),
            InstallerType::Font => Ok(Self::Font),
            InstallerType::Zip | InstallerType::Pwa => Err(TryFromInstallerTypeError),
        }
    }
}

impl fmt::Display for InstallerType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

/// The error returned when a value isn't a valid [`InstallerType`].
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[error("unknown installer type")]
#[non_exhaustive]
pub struct ParseInstallerTypeError;

impl FromStr for InstallerType {
    type Err = ParseInstallerTypeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "msix" => Ok(Self::Msix),
            "msi" => Ok(Self::Msi),
            "appx" => Ok(Self::Appx),
            "exe" => Ok(Self::Exe),
            "zip" => Ok(Self::Zip),
            "inno" => Ok(Self::Inno),
            "nullsoft" => Ok(Self::Nullsoft),
            "wix" => Ok(Self::Wix),
            "burn" => Ok(Self::Burn),
            "pwa" => Ok(Self::Pwa),
            "portable" => Ok(Self::Portable),
            "font" => Ok(Self::Font),
            _ => Err(ParseInstallerTypeError),
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use rstest::rstest;

    use super::{InstallerType, NestedInstallerType, TryFromInstallerTypeError};

    #[rstest]
    fn not_a_nested_installer_type(
        #[values(InstallerType::Zip, InstallerType::Pwa)] installer_type: InstallerType,
    ) {
        let error = NestedInstallerType::try_from(installer_type).unwrap_err();

        assert_eq!(error, TryFromInstallerTypeError);
        assert_eq!(
            error.to_string(),
            "nested installer type must not be `zip` or `pwa`"
        );
    }
}

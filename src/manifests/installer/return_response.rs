use core::fmt;

/// The response that WinGet gives for an installer return code.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub enum ReturnResponse {
    PackageInUse,
    PackageInUseByApplication,
    InstallInProgress,
    FileInUse,
    MissingDependency,
    DiskFull,
    InsufficientMemory,
    InvalidParameter,
    NoNetwork,
    ContactSupport,
    RebootRequiredToFinish,
    RebootRequiredForInstall,
    RebootInitiated,
    CancelledByUser,
    AlreadyInstalled,
    Downgrade,
    BlockedByPolicy,
    SystemNotSupported,
    Custom,
}

impl ReturnResponse {
    /// Returns the return response as it's written in a manifest, such as `packageInUse`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PackageInUse => "packageInUse",
            Self::PackageInUseByApplication => "packageInUseByApplication",
            Self::InstallInProgress => "installInProgress",
            Self::FileInUse => "fileInUse",
            Self::MissingDependency => "missingDependency",
            Self::DiskFull => "diskFull",
            Self::InsufficientMemory => "insufficientMemory",
            Self::InvalidParameter => "invalidParameter",
            Self::NoNetwork => "noNetwork",
            Self::ContactSupport => "contactSupport",
            Self::RebootRequiredToFinish => "rebootRequiredToFinish",
            Self::RebootRequiredForInstall => "rebootRequiredForInstall",
            Self::RebootInitiated => "rebootInitiated",
            Self::CancelledByUser => "cancelledByUser",
            Self::AlreadyInstalled => "alreadyInstalled",
            Self::Downgrade => "downgrade",
            Self::BlockedByPolicy => "blockedByPolicy",
            Self::SystemNotSupported => "systemNotSupported",
            Self::Custom => "custom",
        }
    }
}

impl fmt::Display for ReturnResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::ReturnResponse;

    #[test]
    fn size() {
        assert_eq!(size_of::<ReturnResponse>(), size_of::<u8>());
        assert_eq!(
            size_of::<ReturnResponse>(),
            size_of::<Option<ReturnResponse>>()
        );
    }
}

//! Checks that the public types have the traits that code using this crate expects of them.

use std::{error::Error, fmt::Debug, hash::Hash};

use winget_types::{
    DefaultLocaleManifest, InstallerManifest, LanguageTagError, LengthError, LocaleManifest,
    ManifestVersionError, PackageIdentifierError, PackageVersionError, Sha256StringError,
    TooManyItemsError, VersionManifest,
    installer::{
        ChannelError, CommandError, DisplayVersionError, DscV3ResourceTypeError,
        DuplicateReturnCodeError, FileExtensionError, MarketError, MarketsError,
        MinimumOsVersionError, ParseArchitectureError, ParseCapabilityError,
        ParseInstallerTypeError, ParsePlatformError, ParseScopeError, ParseUpgradeBehaviorError,
        PortableCommandAliasError, PowerShellModuleNameError, PowerShellResourceNameError,
        ProtocolError, ReleaseDateError, ReturnCodesError, TryFromInstallerTypeError,
        authentication::ParseAuthenticationTypeError, switches::SwitchError,
    },
    locale::{
        AuthorError, CopyrightError, DescriptionError, InstallationNotesError, LicenseError,
        MonikerError, PackageNameError, PublisherError, ReleaseNotesError, ShortDescriptionError,
        TagError,
    },
    url::HttpUrlError,
};

const fn has_common_traits<T: Clone + Debug + Ord + Hash>() {}

/// The traits of the standard library's errors, such as [`TryFromIntError`].
///
/// [`TryFromIntError`]: std::num::TryFromIntError
const fn is_error<T: Error + Copy + Eq + Send + Sync + 'static>() {}

/// The traits of an error that holds a value that isn't [`Copy`].
const fn is_clone_error<T: Error + Clone + Eq + Send + Sync + 'static>() {}

/// The traits of an error that holds a value that isn't [`Eq`].
const fn is_partial_eq_error<T: Error + Copy + PartialEq + Send + Sync + 'static>() {}

/// A manifest can only derive these if its fields have them too, so this also covers the types of
/// the fields.
#[test]
fn manifests_have_common_traits() {
    has_common_traits::<InstallerManifest>();
    has_common_traits::<DefaultLocaleManifest>();
    has_common_traits::<LocaleManifest>();
    has_common_traits::<VersionManifest>();
}

#[test]
fn errors_have_the_traits_of_a_standard_library_error() {
    macro_rules! assert_errors {
        ($($error:ty),* $(,)?) => {
            $(is_error::<$error>();)*
        };
    }

    assert_errors!(
        AuthorError,
        ChannelError,
        CommandError,
        CopyrightError,
        DescriptionError,
        DisplayVersionError,
        DscV3ResourceTypeError,
        DuplicateReturnCodeError,
        FileExtensionError,
        HttpUrlError,
        InstallationNotesError,
        LengthError,
        LicenseError,
        MarketError,
        MarketsError,
        MonikerError,
        PackageIdentifierError,
        PackageNameError,
        PackageVersionError,
        ParseArchitectureError,
        ParseAuthenticationTypeError,
        ParseInstallerTypeError,
        ParsePlatformError,
        ParseScopeError,
        ParseUpgradeBehaviorError,
        PortableCommandAliasError,
        PowerShellModuleNameError,
        PowerShellResourceNameError,
        ProtocolError,
        PublisherError,
        ReleaseDateError,
        ReleaseNotesError,
        ReturnCodesError,
        Sha256StringError,
        ShortDescriptionError,
        SwitchError<512>,
        TagError,
        TooManyItemsError,
        TryFromInstallerTypeError,
    );

    // These can hold a `ParseIntError`
    is_clone_error::<ManifestVersionError>();
    is_clone_error::<MinimumOsVersionError>();

    // This can hold a `heapless::String`
    is_clone_error::<ParseCapabilityError>();

    // The `icu_locale` error that this can hold isn't `Eq`
    is_partial_eq_error::<LanguageTagError>();
}

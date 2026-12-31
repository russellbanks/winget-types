# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Releases up to and including
0.6.0 are described in the [GitHub releases](https://github.com/russellbanks/winget-types/releases).

Entries marked **Breaking** may need changes in code that uses this crate.

## [Unreleased]

### Added

- `InstallerManifest::flatten`, which moves the root values into the installers that inherit
  them, so each installer can be read or changed on its own before `optimize` moves the shared
  values back.
  ([#34](https://github.com/russellbanks/winget-types/pull/34))
- `Switches::or`, `ReturnCodes::or` and `InstallationMetadata::or`, which fill in the values that
  are missing from a fallback.
  ([#34](https://github.com/russellbanks/winget-types/pull/34))
- `Installer::effective_installer_type`, which returns the nested installer type for a ZIP and the
  installer type for any other installer.
- `InstallerManifest::new`, `DefaultLocaleManifest::new` and `LocaleManifest::new`, which take the
  values the manifest schema requires, as `VersionManifest::new` does.
- `Installer::new`, which makes an `Installer` from its architecture, URL and SHA-256 hash, the
  values the manifest schema requires.
  ([#74](https://github.com/russellbanks/winget-types/pull/74))
- `NestedInstallerFile::new`, which makes a `NestedInstallerFile` from its relative file path.
- `InstalledFile::new`, which makes an `InstalledFile` from its relative file path.
- `Moniker::new` and `Moniker::MAX_CHAR_LENGTH`, as the other locale types have.
  ([#93](https://github.com/russellbanks/winget-types/pull/93))
- `LanguageTag::language`, `LanguageTag::script` and `LanguageTag::region`.
  ([#26](https://github.com/russellbanks/winget-types/pull/26))
- `InstallerReturnCode::to_bits` and `InstallerReturnCode::from_bits` for the 32-bit DWORD that
  WinGet uses, where `-1` and `4294967295` are the same exit code.
  ([#22](https://github.com/russellbanks/winget-types/pull/22))
- `TryFrom<i64>` and `TryFrom<u64>` for `InstallerReturnCode`, and `From<InstallerReturnCode>` for
  `i64`.
  ([#22](https://github.com/russellbanks/winget-types/pull/22))
- `Sha256String::new`, `FromStr` and `Sha256StringError` for parsing a hash.
  ([#21](https://github.com/russellbanks/winget-types/pull/21))
- `Sha256String::from_bytes`, `Sha256String::as_bytes` and conversions to and from `[u8; 32]`.
  ([#40](https://github.com/russellbanks/winget-types/pull/40))
- `HttpUrl` and `HttpUrlError`, for a URL that the manifest schema accepts.
  ([#68](https://github.com/russellbanks/winget-types/pull/68))
- `BoundedSet` and `BoundedVec`, a `BTreeSet` and a `Vec` with a maximum number of items, and
  `TooManyItemsError`, which is returned when a list would go over it.
- `BoundedString` and `BoundedPath`, a string and a Windows path that aren't empty and have a maximum
  number of characters, and `LengthError`, which is returned for a value that breaks either rule.
  ([#75](https://github.com/russellbanks/winget-types/pull/75))
- Type aliases for every list, string and path that the manifest schema limits, such as `Commands`
  for `BoundedSet<Command, 16>`, `ProductCode` for `BoundedString<255>` and
  `NestedInstallerFilePath` for `BoundedPath<512>`.
  ([#87](https://github.com/russellbanks/winget-types/pull/87))
- `DisplayVersion`, `PowerShellModuleName`, `PowerShellResourceName` and `DscV3ResourceType`, with an
  error type for each.
  ([#75](https://github.com/russellbanks/winget-types/pull/75))
- `ManifestTypeOf`, the type of one kind of manifest, which can't hold the type of another.
  ([#77](https://github.com/russellbanks/winget-types/pull/77))
- `ReturnCodesError`, `ReturnCodes::MAX_SUCCESS_CODES` and
  `ReturnCodes::MAX_EXPECTED_RETURN_CODES`.
- `as_str` and `AsRef<str>` for `Platform`, `UnsupportedArgument` and
  `UnsupportedOsArchitecture`.
  ([#44](https://github.com/russellbanks/winget-types/pull/44))
- `as_str` for `ElevationRequirement`, `IconTheme`, `InstallMode`, `ManifestType`, `RepairBehavior`
  and `UpgradeBehavior`.
  ([#80](https://github.com/russellbanks/winget-types/pull/80))
- `InstallerSwitch::as_str`.
  ([#42](https://github.com/russellbanks/winget-types/pull/42))
- `ReleaseDate` and `ReleaseDateError`, with conversions to and from the date types of chrono, jiff
  and time behind the features of the same names.
  ([#48](https://github.com/russellbanks/winget-types/pull/48))
- The capabilities `bluetooth.genericAttributeProfile`, `bluetooth.rfcomm`,
  `offlineMapsManagement` and `systemAIModels`.
- The restricted capabilities `childWebContent`, `lpacMedia` and nine `isolatedWin32-*`
  capabilities, such as `isolatedWin32-print` and `isolatedWin32-sysTrayIcon`.
- **Breaking:** the font extensions `otf`, `ttf`, `fnt`, `ttc` and `otc` in
  `VALID_FILE_EXTENSIONS`, since WinGet supports font installers as of 1.12. The constant's type
  changes from `[&str; 7]` to `[&str; 12]`.
- `Clone`, `Debug`, `Eq`, `PartialEq`, `Ord`, `PartialOrd` and `Hash` for `DefaultLocaleManifest` and
  `LocaleManifest`, `Clone`, `Debug` and `Hash` for `Icon`, and `Debug` for `IconResolution`.
  ([#99](https://github.com/russellbanks/winget-types/pull/99))
- `Clone` for every error type, and `Copy` for every one except `ManifestVersionError`,
  `MinimumOsVersionError` and `ParseCapabilityError`, which can hold a value that isn't `Copy`.
  ([#99](https://github.com/russellbanks/winget-types/pull/99))
- Re-exports of public types that couldn't be named before, such as `InstalledFile`,
  `InstalledFileType`, `ParseInstallerTypeError`, `ManifestVersionError` and `DscV3`.
  ([#21](https://github.com/russellbanks/winget-types/pull/21))
- Re-exports of `compact_str`, `enumset`, `heapless` and `typed_path`, since their types appear
  in the public API.
  ([#24](https://github.com/russellbanks/winget-types/pull/24),
  [#40](https://github.com/russellbanks/winget-types/pull/40),
  [#44](https://github.com/russellbanks/winget-types/pull/44),
  [#46](https://github.com/russellbanks/winget-types/pull/46))
- Crate documentation with examples and a list of the features, and documentation for every public
  type, function, constant and module. On docs.rs, items that need a feature are labelled with it.
  ([#50](https://github.com/russellbanks/winget-types/pull/50))

### Changed

- **Breaking:** every URL field is an `HttpUrl`, in place of `DecodedUrl`, `url::Url` or a type for
  one field, such as `LicenseUrl`. `HttpUrl` keeps percent-escapes as they're written, where
  `DecodedUrl` decoded escapes in the path, such as `%2B` to `+`. A server can treat an escaped
  character differently from the character itself: of the 663 URLs in winget-pkgs whose path
  `DecodedUrl` changed, the installer on one server downloaded with `%2B` but returned 403 for
  `+`. `HttpUrl` has `Deref` to `Url` but not `DerefMut`, since changing the URL in place could
  break its rules.
  ([#68](https://github.com/russellbanks/winget-types/pull/68),
  [#86](https://github.com/russellbanks/winget-types/pull/86))
- **Breaking:** the lists that the manifest schema limits can't hold more items than it allows, and a
  manifest with more fails to deserialize. Only `Markets` was limited before. The fields that were
  a `BTreeSet` or a `Vec`, such as `commands`, `tags` and `installers`, are a `BoundedSet` or a
  `BoundedVec` with the limit in the type, such as `BoundedSet<Command, 16>`. They're read in the
  same way, but `insert` and `push` return a `Result`. Convert an array with `into`, which checks its
  length when it's compiled, and a `Vec`, `BTreeSet` or iterator with `try_into` or
  `try_from_iter`.
- **Breaking:** `AppsAndFeaturesEntries` is an alias of `BoundedVec<AppsAndFeaturesEntry, 128>` in
  place of its own type. `len` and `is_empty` count an entry without any values, which they skipped
  before, although `iter` returned it. `push` returns a `Result`, `try_into` and `try_from_iter`
  replace `into` for a `Vec` and `FromIterator`, and a single entry is converted with
  `[entry].into()` in place of `entry.into()`. A list where no entry has a value is still left out
  when a manifest is written.
  ([#97](https://github.com/russellbanks/winget-types/pull/97))
- **Breaking:** `InstallationMetadata::new` and `PowerShellModule::new` take their list as an array,
  a `BoundedSet` or a `BoundedVec` in place of any iterator.
- **Breaking:** the fields that were a plain string or path are checked against the manifest schema,
  and a manifest that breaks one fails to deserialize. Any value was accepted before. Parse a value
  with `parse` or `new` in place of `into`.
  ([#75](https://github.com/russellbanks/winget-types/pull/75))
  - The product codes, the upgrade code, the Windows features, Windows libraries and external
    dependencies, the display name and publisher of an `AppsAndFeaturesEntry`, the display name and
    invocation parameter of an `InstalledFile`, and the label and text of an `Agreement` are a
    `BoundedString` with the limit in the type, such as `BoundedString<255>`.
  - The default install location and the relative file paths of `InstalledFile` and
    `NestedInstallerFile` are a `BoundedPath`, which `InstallationMetadata::new`,
    `InstallationMetadata::new_install_location`, `InstalledFile::new` and
    `NestedInstallerFile::new` take.
  - `AppsAndFeaturesEntry::display_version` is a `DisplayVersion` in place of a `Version`, and is
    `None` when the manifest's value is only whitespace.
  - The names of a `PowerShellModule` and a `PowerShellResource` and the type of a `DscV3Resource`
    are a `PowerShellModuleName`, a `PowerShellResourceName` and a `DscV3ResourceType`, which their
    `new` functions take.
- **Breaking:** a `LanguageTag` is checked against the manifest schema, which only allows letters and
  hyphens and at most 20 characters, so a tag such as `es-419` fails to parse or deserialize with the
  new `LanguageTagError`. `LanguageTag::new` returns a `Result` and is no longer a `const fn`, and
  `FromStr` returns a `LanguageTagError` in place of an `icu_locale::ParseError`.
  ([#92](https://github.com/russellbanks/winget-types/pull/92))
- **Breaking:** a manifest whose `ManifestType` is the type of another manifest fails to deserialize,
  as the manifest schema gives each manifest a fixed type. Any type was accepted before, so a default
  locale manifest could be read as a `LocaleManifest`, which dropped its moniker. The `manifest_type`
  field of each manifest is a `ManifestTypeOf`, such as `ManifestTypeOf<LocaleManifest>`, in place of
  a `ManifestType`, so it can't be set to another type. Use `Manifest::TYPE` for the `ManifestType`,
  such as `LocaleManifest::TYPE`. A manifest without a type is still accepted.
  ([#77](https://github.com/russellbanks/winget-types/pull/77))
- **Breaking:** the fields of `Installer` and `InstallerManifest` that are `true` or `false` are an
  `Option<bool>` in place of a `bool`: `aborts_terminal`, `install_location_required`,
  `require_explicit_upgrade`, `display_install_warnings`, `download_command_prohibited` and
  `archive_binaries_depend_on_path`. `None` is a field that isn't set, which an installer inherits
  from the root. WinGet uses `false` for a field that neither sets, as `unwrap_or_default` does.
  ([#79](https://github.com/russellbanks/winget-types/pull/79))
- **Breaking:** `NestedInstallerFiles` is renamed to `NestedInstallerFile`, since it's only one file.
  `NestedInstallerFiles` is now an alias for a set of them.
  ([#87](https://github.com/russellbanks/winget-types/pull/87))
- **Breaking:** `DocumentLabel` is an alias of `BoundedString<100>`, as the label of an `Agreement`
  is, so a label that isn't valid is a `LengthError`.
  ([#86](https://github.com/russellbanks/winget-types/pull/86),
  [#87](https://github.com/russellbanks/winget-types/pull/87))
- **Breaking:** the resource and scope of a `MicrosoftEntraIdAuthenticationInfo` are aliases of
  `BoundedString<512>`, so a value that isn't valid is a `LengthError` in place of a `ResourceError`
  or a `ScopeError`. The scope is renamed from `Scope` to `AuthenticationScope`, as
  `installer::Scope` is the scope of an installer, and is also exported from `authentication`.
  ([#98](https://github.com/russellbanks/winget-types/pull/98))
- **Breaking:** the variants of `Markets` hold a `BoundedSet<Market, 256>`, so they can't be built
  with too many markets.
- **Breaking:** a URL must start with `http://` or `https://` and have at most 2048 characters, as
  the manifest schema requires, or it fails to parse or deserialize with `HttpUrlError`. Any URL
  was accepted before, such as `ftp://` or `file:///C:/setup.exe`. `Icon::new` takes an `HttpUrl`.
  ([#68](https://github.com/russellbanks/winget-types/pull/68))
- **Breaking:** the enums and error types are `#[non_exhaustive]`, so a later release can add a
  value, such as a capability or an installer type, or an error variant without breaking code
  that uses this crate. A `match` on one of them needs a `_` arm, and the error structs, such as
  `ParseScopeError`, can't be built outside this crate. `Markets`, which are either allowed or
  excluded, stay exhaustive.
- **Breaking:** `InstallerReturnCode` is a struct in place of an enum, so its `Positive` and
  `Negative` variants are removed. A `Negative` could be built with a positive number, which wasn't
  equal to the same number in a `Positive`. Make one with `new`, `from_u32`, `from_i32` or from a
  `NonZero` integer, and read it with `get`, `to_u32`, `to_i32`, `is_positive` or `is_negative`.
  ([#88](https://github.com/russellbanks/winget-types/pull/88))
- **Breaking:** the `Manifest` trait is sealed, so a later release can add a method or a constant to
  it without breaking code that uses this crate. It can still be used as a bound, such as
  `M: Manifest`, but it can't be implemented for a type outside this crate.
  ([#82](https://github.com/russellbanks/winget-types/pull/82))
- **Breaking:** the errors returned when a string isn't the name of a value follow the standard
  library's `ParseIntError` naming, as `ParseArchitectureError` already did.
  `AuthenticationTypeParseError`, `InstallerTypeParseError`, `PlatformParseError`,
  `ScopeParseError` and `UpgradeBehaviorParseError` are renamed to `ParseAuthenticationTypeError`,
  `ParseInstallerTypeError`, `ParsePlatformError`, `ParseScopeError` and
  `ParseUpgradeBehaviorError`, and `CapabilityError` to `ParseCapabilityError`.
- **Breaking:** converting an `InstallerType` to a `NestedInstallerType` fails with the new
  `TryFromInstallerTypeError` in place of `()`, so the error has a message and works with `?`.
  `Zip` and `Pwa` are still the types that can't be converted.
  ([#90](https://github.com/russellbanks/winget-types/pull/90))
- **Breaking:** a `Moniker` that's empty or too long fails with the new `MonikerError` in place of
  `TagError`, whose message was about a tag.
  ([#93](https://github.com/russellbanks/winget-types/pull/93))
- **Breaking:** `MinimumOSVersion`, `MinimumOSVersionError` and `UnsupportedOSArchitecture` are
  renamed to `MinimumOsVersion`, `MinimumOsVersionError` and `UnsupportedOsArchitecture`, as
  Rust names treat an acronym as one word, like `Url` in `PackageUrl`. The manifest keys
  `MinimumOSVersion` and `UnsupportedOSArchitectures` are unchanged.
- **Breaking:** the parts of a `MinimumOsVersion` are named as Windows names them: major, minor,
  build and revision. `patch` is renamed to `build`, and what was `build` is now `revision`. Code
  that calls `build` still compiles but gets a different part: for `10.0.17763.1` it returns
  `17763`, where it returned `1` before.
- **Breaking:** `sha_256` is spelled `sha256` in every name, as `InstalledFile` and `Icon` already
  spell it. The `sha_256` and `signature_sha_256` fields of `Installer` are renamed to `sha256` and
  `signature_sha256`, and the `utils::sha_256` module to `utils::sha256`. The manifest keys
  `InstallerSha256` and `SignatureSha256` are unchanged, and `Sha256String` is still exported from
  the crate root too.
  ([#71](https://github.com/russellbanks/winget-types/pull/71))
- **Breaking:** the `document_label` and `document_url` fields of `Documentation` are renamed to
  `label` and `url`, as `Agreement` and `Icon` name theirs. The manifest keys `DocumentLabel` and
  `DocumentUrl` are unchanged.
  ([#85](https://github.com/russellbanks/winget-types/pull/85))
- **Breaking:** `as_str` of `Architecture`, `AuthenticationType` and `Scope`, `is_user` and
  `is_machine` of `Scope`, and the methods that return a part of a `ManifestVersion` or a
  `MinimumOsVersion` take `self` in place of `&self`, as the types are small and `Copy`. A call such
  as `scope.as_str()` is unchanged, but a path such as `Scope::as_str` takes a `Scope` rather than a
  `&Scope`.
  ([#84](https://github.com/russellbanks/winget-types/pull/84))
- Error messages follow the standard library's style: they're lowercase sentences without trailing
  punctuation, such as `package identifier must not be empty`, and say what a valid value is,
  such as ``platform must be `Windows.Desktop` or `Windows.Universal` ``. A part of a
  `ManifestVersion` or `MinimumOsVersion` that fails to parse names the version and the rule it
  breaks, such as `manifest version part must not be greater than 65535`, `must only have digits`
  or `must not be empty`, with the `ParseIntError` as its `source`.
- **Breaking:** `Installer` and `InstallerManifest` hold their capabilities and restricted
  capabilities in one `capabilities` field of the new `Capabilities` type, in place of
  `capabilities` and `restricted_capabilities`. The manifest keys are unchanged.
  ([#53](https://github.com/russellbanks/winget-types/pull/53))
- The `std` feature is on by default. Turn off the default features for `no_std`.
  ([#50](https://github.com/russellbanks/winget-types/pull/50))
- **Breaking:** `PathBuf` and `Path` are typed-path's `Utf8WindowsPathBuf` and
  `Utf8WindowsPath`, so paths follow Windows rules on every platform. They were camino's
  `Utf8PathBuf` and `Utf8Path`, which follow the rules of the platform the crate is built for.
  Builds without `std` also use these types, where they were `String` and `str`.
  ([#46](https://github.com/russellbanks/winget-types/pull/46))
- **Breaking:** `Installer` and `InstallerManifest` hold their success codes and expected return
  codes in one `return_codes` field of the new `ReturnCodes` type, in place of `success_codes` and
  `expected_return_codes`. The manifest keys are unchanged. A manifest where an expected return
  code repeats another return code now fails to deserialize with `DuplicateReturnCodeError`.
  ([#23](https://github.com/russellbanks/winget-types/pull/23))
- **Breaking:** capabilities and restricted capabilities are stored as `EnumSet<Capability>` and
  `EnumSet<RestrictedCapability>` in place of a `BTreeSet`.
  ([#44](https://github.com/russellbanks/winget-types/pull/44))
- **Breaking:** `Platform` and `UnsupportedOsArchitecture` are enums for a single value, and the
  installer fields that list them are an `EnumSet`. Their flag constants are now variants, such as
  `Platform::WindowsDesktop`.
  ([#44](https://github.com/russellbanks/winget-types/pull/44))
- **Breaking:** `InstallModes` is replaced by `EnumSet<InstallMode>` and `UnsupportedArguments` by
  `EnumSet<UnsupportedArgument>`.
  ([#44](https://github.com/russellbanks/winget-types/pull/44))
- **Breaking:** the `Display` of a set of platforms, install modes, unsupported arguments or
  unsupported OS architectures writes each value's name, such as
  `Windows.Desktop | Windows.Universal`, rather than the names of the flag constants.
  ([#44](https://github.com/russellbanks/winget-types/pull/44))
- **Breaking:** the `Display` of `ElevationRequirement`, `IconTheme`, `InstallMode`, `ManifestType`,
  `RepairBehavior`, `ReturnResponse` and `UpgradeBehavior`, and `ReturnResponse::as_str`, give the
  value as it's written in a manifest, as the other enums do. They gave a label before, such as
  `Package in use` for `packageInUse`. Use your own text to show one of these values to people.
  ([#80](https://github.com/russellbanks/winget-types/pull/80))
- **Breaking:** `FromStr` for `UpgradeBehavior` parses the value as it's written in a manifest, such
  as `uninstallPrevious`. It only accepted names such as `UninstallPrevious` before.
  ([#80](https://github.com/russellbanks/winget-types/pull/80))
- **Breaking:** `Sha256String` is stored as the 32 bytes it encodes and is `Copy`. `as_str` is
  replaced by `to_hex`, which returns a `heapless::String<64>`.
  ([#40](https://github.com/russellbanks/winget-types/pull/40))
- **Breaking:** `InstallerSwitch` is stored as one string. `iter` and `IntoIterator` for a borrowed
  switch yield `&str`, the owned `IntoIterator` impls are removed, and `push` takes
  `AsRef<str>`.
  ([#42](https://github.com/russellbanks/winget-types/pull/42))
- **Breaking:** `InstallerSwitch::push` returns a `Result`, and leaves the switch unchanged if it
  would go over its maximum length. The length wasn't checked before, so a switch could be written
  to a manifest that then failed to deserialize.
  ([#76](https://github.com/russellbanks/winget-types/pull/76))
- **Breaking:** `SilentSwitch` and `SilentWithProgressSwitch` are aliases of `InstallerSwitch<512>`,
  as `LogSwitch` and the others with that limit already were, in place of types that wrap it.
  ([#86](https://github.com/russellbanks/winget-types/pull/86))
- **Breaking:** structs have public fields in place of getters, so a value can be read or changed
  in place, such as `switches.silent` rather than `switches.silent()`. An optional field is an
  `Option<T>`, where most getters returned an `Option<&T>` or `Option<&str>`.
  - The fields of `AppsAndFeaturesEntry`, `DscV3Resource`, `ExpectedReturnCode`, `InstalledFile`,
    `PackageDependency`, `Switches` and `VersionManifest` are now public. This includes the install
    location switch, which had no getter.
  - The fields of `InstallationMetadata`, which had no getters, are now public too, so they can be
    read.
  - The getters of `Dependencies`, `DscV3`, `PowerShellModule` and `PowerShellResource`, whose
    fields were already public, are removed, along with `PowerShellResource::as_str`.
  - `VersionManifest::manifest_version` is now only a method of the `Manifest` trait.

  ([#34](https://github.com/russellbanks/winget-types/pull/34),
  [#63](https://github.com/russellbanks/winget-types/pull/63),
  [#70](https://github.com/russellbanks/winget-types/pull/70),
  [#73](https://github.com/russellbanks/winget-types/pull/73))
- **Breaking:** `Installer::merge_with` replaces a switch of `other` with the same switch of `self`
  rather than adding to it, and always keeps the architecture, URL and hashes of `self`.
  ([#34](https://github.com/russellbanks/winget-types/pull/34))
- **Breaking:** `Version` equality follows its ordering, so `latest` and `latest.0` are no longer
  equal.
  ([#43](https://github.com/russellbanks/winget-types/pull/43))
- **Breaking:** `Version` compares the text after a number without its case, as WinGet does, so
  `1.0-RC1` and `1.0-rc1` are equal. A part that is too large for a `u64` is compared as text rather
  than as 0, and a part can start with a sign.
  ([#100](https://github.com/russellbanks/winget-types/pull/100))
- **Breaking:** the `package-family-name` re-export is updated to version 4.
  ([#33](https://github.com/russellbanks/winget-types/pull/33))
- **Breaking:** the `release_date` of an `Installer` and an `InstallerManifest` is the new
  `ReleaseDate` type, whatever features are enabled. It was a chrono, time or jiff date depending on
  which of those features were enabled, or a `CompactString` without them, so enabling a feature
  could break code elsewhere in the dependency graph. The `chrono`, `jiff` and `time` features now
  add conversions between `ReleaseDate` and each crate's date type. Without those features, a
  release date that isn't a valid `YYYY-MM-DD` date now fails to deserialize.
  ([#48](https://github.com/russellbanks/winget-types/pull/48))
- The `serde` and `std` features no longer enable the matching features of chrono, jiff or time.
  ([#48](https://github.com/russellbanks/winget-types/pull/48))
- `InstallerManifest::optimize` inherits root values as WinGet does. An installer that sets any
  dependency replaces all the root dependencies, while each switch, each return code list and each
  installation metadata value is inherited on its own. The product code, Apps & Features entries,
  package family name and nested installer fields are only inherited by the installer types that use
  them, so an MSIX no longer gets the product code of an EXE. They only move to the root if every
  installer uses them. A root value that no installer inherits is removed, as is a product code or
  Apps & Features entry on an installer whose type can't have one, which WinGet's validation rejects.
  ([#34](https://github.com/russellbanks/winget-types/pull/34),
  [#103](https://github.com/russellbanks/winget-types/pull/103))
- `Architecture::from_url` finds architectures in URL query parameters, such as `arch=x64`, and next
  to a `+` or a percent-escape, such as `%20x64%20`. It also recognizes `winarm64` as ARM64.
- `Version` stores only its string, so it's 24 bytes instead of 224 and a version of up to 24 bytes
  doesn't allocate. Parsing is about 13 times faster and cloning about 60 times faster, while
  comparing two versions is slower, since both are parsed again.
  ([#43](https://github.com/russellbanks/winget-types/pull/43))
- `Market` is stored inline as two bytes and is `Copy`.
  ([#39](https://github.com/russellbanks/winget-types/pull/39))
- `ManifestVersion`, `MinimumOsVersion`, `Sha256String` and `Market` deserialize
  without allocating an intermediate string.
  ([#24](https://github.com/russellbanks/winget-types/pull/24))
- An `InstallerReturnCode` out of range reports the valid range when deserializing, rather than
  "did not match any variant".
  ([#22](https://github.com/russellbanks/winget-types/pull/22))

### Removed

- **Breaking:** the `camino` re-export, in favor of `typed_path`.
  ([#46](https://github.com/russellbanks/winget-types/pull/46))
- **Breaking:** `Default` for `InstallerManifest`, `DefaultLocaleManifest`, `LocaleManifest`,
  `VersionManifest`, `PackageIdentifier` and `PackageVersion`. The default package identifier and
  package version were empty, which neither type accepts, so a default manifest was written with
  `PackageIdentifier: ''` and couldn't be read back. Use each manifest's `new` instead, such as
  `..InstallerManifest::new(identifier, version)` in place of `..InstallerManifest::default()`.
- **Breaking:** `Default` for `Publisher`, `PackageName` and `ShortDescription`, which were
  placeholders such as `Publisher` and `Short description` that a manifest shouldn't be written
  with. `License` keeps its default of `Proprietary`, the value the manifest schema says to use
  when a product's license isn't known.
- **Breaking:** `Default` for `Installer`, `Sha256String` and `ReleaseNotes`. A default installer was
  written with the URL `https://example.com/` and a hash of zeros, and default release notes were
  empty, which `ReleaseNotes::new` doesn't accept. Use `Installer::new` instead, such as
  `..Installer::new(architecture, url, sha256)` in place of `..Installer::default()`.
  ([#74](https://github.com/russellbanks/winget-types/pull/74))
- **Breaking:** `Default` for `PowerShellResource` and `DscV3Resource`, whose default name and type
  were empty, which the manifest schema doesn't allow.
  ([#75](https://github.com/russellbanks/winget-types/pull/75))
- **Breaking:** `Default` for `ManifestType`, which was `Installer`, a placeholder that's wrong for
  the other kinds of manifest. Name the type instead, such as `ManifestType::Installer`, or use
  `Manifest::TYPE`.
  ([#81](https://github.com/russellbanks/winget-types/pull/81))
- **Breaking:** the builders of `Switches`, `InstalledFile`, `Dependencies` and
  `AppsAndFeaturesEntry`. Set the public fields instead, starting from `Default::default()` or
  `InstalledFile::new`, such as `Switches { silent: Some(switch), ..Switches::default() }`.
- **Breaking:** `TryFrom<CompactString>` for `ManifestVersion`, `MinimumOsVersion`,
  `Sha256String` and `Market`. `FromStr` accepts the same input.
  ([#24](https://github.com/russellbanks/winget-types/pull/24))
- **Breaking:** `ManifestVersionError::NoMajorVersion` and `MinimumOsVersionError::NoVersionParts`,
  which were never returned. An empty version still fails with `InvalidPart`.
  ([#91](https://github.com/russellbanks/winget-types/pull/91))
- **Breaking:** `DecodedUrl`, in favor of `HttpUrl`.
  ([#68](https://github.com/russellbanks/winget-types/pull/68))
- **Breaking:** `CopyrightUrl`, `LicenseUrl`, `PackageUrl`, `PublisherSupportUrl`, `PublisherUrl` and
  `ReleaseNotesUrl`, in favor of `HttpUrl`.
  ([#86](https://github.com/russellbanks/winget-types/pull/86))
- The `base16ct`, `bitflags`, `bon`, `camino`, `percent-encoding` and `smallvec` dependencies.

### Fixed

- **Breaking:** the agreements, documentations and icons of a `DefaultLocaleManifest` and a
  `LocaleManifest` keep the order they're written in, which is the order WinGet shows agreements and
  documentations in. They were sorted before, so reading and writing a manifest could move its
  privacy policy above its terms of service. The fields are a `BoundedVec`, so add an item with
  `push` in place of `insert`. A repeated item is kept, as the manifest schema allows.
  ([#83](https://github.com/russellbanks/winget-types/pull/83))
- An installer's `false`, such as `RequireExplicitUpgrade: false`, is kept, and replaces a `true` at
  the root as it does in WinGet. It was read as if the field was left out, so writing the manifest
  dropped it, and `InstallerManifest::flatten` and `optimize` gave the installer the root's `true`.
  ([#79](https://github.com/russellbanks/winget-types/pull/79))
- The message of `ParseAuthenticationTypeError` names the authentication type. It said "Upgrade
  behavior did not match" before.
- `Architecture::from_url` no longer panics in debug builds when the text before the file extension
  is shorter than an architecture name, such as `a.exe` or `ax64.exe`.
  ([#94](https://github.com/russellbanks/winget-types/pull/94))
- `Markets::add` returns `Ok(false)` for a market that's already in a full `Markets`. It failed with
  `TooManyMarkets` before.
- An optional field written as an empty string, such as `ReleaseNotes: ""` or `Silent: ""` under
  `InstallerSwitches`, deserializes the same as leaving the field out, as WinGet reads every empty
  value as `null`. It failed with an error such as "Switch cannot be empty" before.
- Release notes over 10,000 characters no longer fail with "release notes must not be empty" when
  their first line has 10,000 characters or more. The first line is kept, and cut to 10,000
  characters if it's longer.
  ([#95](https://github.com/russellbanks/winget-types/pull/95))
- A quoted installer return code, such as `"3010"` under `InstallerSuccessCodes`, deserializes as
  the number it holds, as WinGet reads it. It failed with "invalid type: string" before.
- **Breaking:** a part of a `ManifestVersion` or `MinimumOsVersion` with a `+` sign or a leading
  zero, such as `+1.28.0` or `10.0.017763.0`, fails to parse with the new `Sign` or `LeadingZero`
  error, as the manifest schema requires. Both were accepted before and written back without them.
- **Breaking:** `ShortDescription` needs at least 3 characters, as the manifest schema requires.
  `MIN_CHAR_LENGTH` was 2, so a 2-character short description was accepted.
- **Breaking:** `PackageVersion::new` fails with `Empty` for a version that's only whitespace. The
  whitespace is trimmed, so it returned an empty package version before, which couldn't be read back
  from a manifest.
  ([#89](https://github.com/russellbanks/winget-types/pull/89))
- `PackageVersion::new` trims the whitespace around a version before checking it, as deserializing
  one does. It counted that whitespace towards the 128 characters and rejected a tab or line break
  around the version before.
  ([#104](https://github.com/russellbanks/winget-types/pull/104))
- `PackageIdentifier::new` and `PackageVersion::new` reject names that Windows reserves, such as `CON`
  and `..`, as WinGet's validation does. Both are used as file or folder names.
  ([#104](https://github.com/russellbanks/winget-types/pull/104))
- `PortableCommandAlias` trims the whitespace around it, as WinGet does. The whitespace was kept but
  not counted before, so an alias could be written to a manifest with more than the 40 characters
  that the manifest schema allows.
  ([#89](https://github.com/russellbanks/winget-types/pull/89))
- A package identifier of exactly 128 characters, the most the manifest schema allows, no longer
  fails with `TooLong`. The length counted a delimiter after the last part.
- A restricted capability such as `runFullTrust` in the `Capabilities` list no longer fails to
  deserialize. It's kept in that list, as WinGet inherits it with the other capabilities, and
  `InstallerManifest::flatten` and `optimize` move it to the restricted capabilities.
  ([#53](https://github.com/russellbanks/winget-types/pull/53))
- A capability that isn't restricted, such as `internetClient`, in the `RestrictedCapabilities` list
  no longer fails to deserialize. It's kept in that list, as WinGet inherits it with the restricted
  capabilities, and `InstallerManifest::flatten` and `optimize` move it to the other capabilities.
  ([#78](https://github.com/russellbanks/winget-types/pull/78))
- **Breaking:** `InstallerSwitch` keeps its text exactly as it's written. Commas were replaced with
  spaces and repeated spaces were merged, so reading and writing a manifest turned
  `/TASKS="desktopicon,addtopath"` into `/TASKS="desktopicon addtopath"`. Commas no longer separate
  arguments in `iter`, `contains` and `push`, so write `/S /NoRestart` rather than
  `/S, /NoRestart`.
  ([#52](https://github.com/russellbanks/winget-types/pull/52))
- Fields that the WinGet schemas allow to be `null` accept `null`, rather than failing with
  "invalid type: unit value".
  ([#35](https://github.com/russellbanks/winget-types/pull/35),
  [#96](https://github.com/russellbanks/winget-types/pull/96))
- An `Authentication` without `MicrosoftEntraIdAuthenticationInfo` deserializes, as the schema
  doesn't require it.
  ([#35](https://github.com/russellbanks/winget-types/pull/35))
- Deserializing from inputs that can't lend out borrowed strings, such as `from_reader`, a
  `serde_json::Value` or strings with escape sequences, no longer fails with "expected a borrowed
  string".
  ([#36](https://github.com/russellbanks/winget-types/pull/36))
- `InstallerReturnCode` serializes and deserializes with formats that aren't self-describing.
  ([#22](https://github.com/russellbanks/winget-types/pull/22))
- `Sha256String` requires exactly 64 hexadecimal characters when parsed or deserialized, and
  writes them in uppercase. Any string of up to 64 characters was accepted before.
  ([#21](https://github.com/russellbanks/winget-types/pull/21))
- `InstallerManifest::optimize` keeps inherited root values when the installers differ, and leaves
  a manifest without installers unchanged.
  ([#21](https://github.com/russellbanks/winget-types/pull/21))
- `Sha256String::hash_from_reader` retries a read that's interrupted, as `std::io::copy` does. It
  returned the `Interrupted` error before.
  ([#102](https://github.com/russellbanks/winget-types/pull/102))
- `Version::closest` and `PackageVersion::closest` never skip a version that is nearer in order. If
  several versions first differed at the same part and by the same amount, the first in the list or
  the highest pre-release was returned, such as `1.3.9` instead of `1.3.0` for `1.2.3`. Later parts
  are now compared too, so the closest to `2.0.0` is `1.9.9` instead of `3.0.0`. `latest` and
  `unknown` were also read as version 0. They're now the greatest and the least version, as in
  comparisons.
  ([#105](https://github.com/russellbanks/winget-types/pull/105))
- `Version` hashes `latest` and `unknown` without their case, so `Hash` agrees with equality.
  ([#43](https://github.com/russellbanks/winget-types/pull/43))

[Unreleased]: https://github.com/russellbanks/winget-types/compare/v0.6.0...HEAD

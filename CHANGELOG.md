# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/2.0.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Releases up to and including
0.6.0 are described in the [GitHub releases](https://github.com/russellbanks/winget-types/releases).

Entries marked **Breaking** may need changes in code that uses this crate.

## [Unreleased]

## [0.7.0] - 2026-12-31

### Changed

- **Breaking:** `MinimumOsVersion::build` now returns the third part of the version instead of the
  fourth, to match Windows, so `10.0.17763.1` gives `17763` instead of `1`. The fourth part is now
  `revision`, and `patch` is removed.
  ([#69](https://github.com/russellbanks/winget-types/pull/69))
- **Breaking:** `Version` now ignores case in the text after a number, so `1.0-RC1` equals
  `1.0-rc1`, and no longer treats `latest` and `latest.0` as equal. Parts too large for a `u64` are
  now compared as text instead of as 0, and a part can start with a sign.
  ([#43](https://github.com/russellbanks/winget-types/pull/43),
  [#100](https://github.com/russellbanks/winget-types/pull/100))
- **Breaking:** `Display` now writes values as they appear in a manifest, such as `packageInUse`
  instead of `Package in use`. This affects `ElevationRequirement`, `IconTheme`, `InstallMode`,
  `ManifestType`, `RepairBehavior`, `ReturnResponse`, `UpgradeBehavior`, and sets of platforms,
  install modes, unsupported arguments and unsupported OS architectures. `ReturnResponse::as_str`
  and `FromStr` for `UpgradeBehavior` now use the manifest value too.
  ([#44](https://github.com/russellbanks/winget-types/pull/44),
  [#80](https://github.com/russellbanks/winget-types/pull/80))
- **Breaking:** `Installer::merge_with` now keeps the switch from `self` when both installers set
  it, instead of joining the two, and always keeps the architecture, URL and hashes of `self`.
  ([#34](https://github.com/russellbanks/winget-types/pull/34))
- `InstallerManifest::optimize` now inherits root values the way WinGet does. For example, an MSIX
  no longer gets the product code of an EXE, and an installer that sets any dependency replaces all
  the root dependencies. Root values that no installer inherits are now removed, and so are product
  codes and Apps & Features entries on installers whose type can't have them.
  ([#34](https://github.com/russellbanks/winget-types/pull/34),
  [#103](https://github.com/russellbanks/winget-types/pull/103))
- **Breaking:** URL fields now use `HttpUrl`, which only accepts `http://` and `https://` URLs of up
  to 2048 characters and doesn't decode percent-escapes. It replaces `url::Url`, `DecodedUrl`,
  `CopyrightUrl`, `LicenseUrl`, `PackageUrl`, `PublisherSupportUrl`, `PublisherUrl` and
  `ReleaseNotesUrl`.
  ([#68](https://github.com/russellbanks/winget-types/pull/68),
  [#86](https://github.com/russellbanks/winget-types/pull/86))
- **Breaking:** lists now use `BoundedSet` or `BoundedVec`, such as `BoundedSet<Command, 16>`, which
  can't hold more items than the schema allows. `insert` and `push` now return a `Result`. Convert
  an array with `into`, and a `Vec`, `BTreeSet` or iterator with `try_into` or `try_from_iter`. This
  includes `Markets` and the lists that `InstallationMetadata::new` and `PowerShellModule::new`
  take.
  ([#72](https://github.com/russellbanks/winget-types/pull/72),
  [#87](https://github.com/russellbanks/winget-types/pull/87))
- **Breaking:** `AppsAndFeaturesEntries` is now an alias of `BoundedVec<AppsAndFeaturesEntry, 128>`,
  so `len` and `is_empty` count entries that have no values. Convert a single entry with
  `[entry].into()` instead of `entry.into()`.
  ([#97](https://github.com/russellbanks/winget-types/pull/97))
- **Breaking:** fields that were a plain string or path now reject empty values and values that are
  too long. They use `BoundedString`, `BoundedPath`, `PowerShellModuleName`,
  `PowerShellResourceName` or `DscV3ResourceType`, so use `parse` or `new` instead of `into`.
  `AppsAndFeaturesEntry::display_version` is now a `DisplayVersion` instead of a `Version`.
  ([#75](https://github.com/russellbanks/winget-types/pull/75),
  [#87](https://github.com/russellbanks/winget-types/pull/87))
- **Breaking:** `DocumentLabel` and the resource and scope of `MicrosoftEntraIdAuthenticationInfo`
  are now aliases of `BoundedString`, and fail with `LengthError` instead of their own errors.
  ([#86](https://github.com/russellbanks/winget-types/pull/86),
  [#87](https://github.com/russellbanks/winget-types/pull/87),
  [#98](https://github.com/russellbanks/winget-types/pull/98))
- **Breaking:** `InstallerSwitch::push` now returns a `Result`, and fails instead of letting the
  switch go over its maximum length.
  ([#76](https://github.com/russellbanks/winget-types/pull/76))
- **Breaking:** manifests now fail to deserialize if their `ManifestType` is for another kind of
  manifest. The `manifest_type` fields are now a `ManifestTypeOf` instead of a `ManifestType`, which
  you can get from `Manifest::TYPE`.
  ([#77](https://github.com/russellbanks/winget-types/pull/77))
- **Breaking:** `Installer` and `InstallerManifest` now have one `return_codes` field instead of
  `success_codes` and `expected_return_codes`. Its type, `ReturnCodes`, rejects an expected return
  code that repeats another return code.
  ([#23](https://github.com/russellbanks/winget-types/pull/23))
- **Breaking:** `LanguageTag` now only accepts letters and hyphens, up to 20 characters, so `es-419`
  is rejected. `new` now returns a `Result` and is no longer a `const fn`, and `FromStr` fails with
  `LanguageTagError` instead of `icu_locale::ParseError`.
  ([#92](https://github.com/russellbanks/winget-types/pull/92))
- **Breaking:** the `release_date` fields are now a `ReleaseDate` instead of a type that depends on
  the enabled features, and only accept a valid `YYYY-MM-DD` date. The `chrono`, `jiff` and `time`
  features now add conversions to and from it, and `serde` and `std` no longer enable features of
  those crates.
  ([#48](https://github.com/russellbanks/winget-types/pull/48))
- **Breaking:** the `jiff` feature now uses jiff 1 instead of 0.2.
  ([#19](https://github.com/russellbanks/winget-types/pull/19))
- **Breaking:** structs now have public fields instead of getters and builders, so
  `switches.silent()` becomes `switches.silent`. `VersionManifest::manifest_version` is now only a
  method of the `Manifest` trait.
  ([#34](https://github.com/russellbanks/winget-types/pull/34),
  [#63](https://github.com/russellbanks/winget-types/pull/63),
  [#70](https://github.com/russellbanks/winget-types/pull/70),
  [#73](https://github.com/russellbanks/winget-types/pull/73))
- **Breaking:** the `bool` fields of `Installer` and `InstallerManifest`, such as
  `require_explicit_upgrade`, are now an `Option<bool>`, which is `None` if the field isn't set. An
  installer's `false` is now kept and overrides a `true` at the root, instead of being dropped.
  ([#79](https://github.com/russellbanks/winget-types/pull/79))
- **Breaking:** `Installer` and `InstallerManifest` now have one `capabilities` field, of the new
  type `Capabilities`, instead of `capabilities` and `restricted_capabilities`.
  ([#53](https://github.com/russellbanks/winget-types/pull/53))
- **Breaking:** capabilities, platforms, install modes, unsupported arguments and unsupported OS
  architectures now use `EnumSet`, such as `EnumSet<InstallMode>` instead of `InstallModes` and
  `EnumSet<UnsupportedArgument>` instead of `UnsupportedArguments`. Flag constants are now variants,
  such as `Platform::WindowsDesktop`.
  ([#44](https://github.com/russellbanks/winget-types/pull/44))
- **Breaking:** `InstallerReturnCode` is now a struct instead of an enum. Make one with `new`,
  `from_u32` or `from_i32`, and read it with `get`, `to_u32` or `to_i32`.
  ([#88](https://github.com/russellbanks/winget-types/pull/88))
- **Breaking:** `InstallerSwitch` is now stored as one string, so `iter` yields `&str`, `push` takes
  `AsRef<str>` and the owned `IntoIterator` impls are removed. `SilentSwitch` and
  `SilentWithProgressSwitch` are now aliases of `InstallerSwitch<512>`.
  ([#42](https://github.com/russellbanks/winget-types/pull/42),
  [#86](https://github.com/russellbanks/winget-types/pull/86))
- **Breaking:** `Sha256String` is now stored as 32 bytes and is `Copy`. Use `to_hex` instead of
  `as_str`.
  ([#40](https://github.com/russellbanks/winget-types/pull/40))
- **Breaking:** `PathBuf` and `Path` now come from typed-path instead of camino, with or without
  `std`, so paths follow Windows rules on every platform. The `typed_path` re-export replaces
  `camino`.
  ([#46](https://github.com/russellbanks/winget-types/pull/46))
- **Breaking:** the error types and every enum except `Markets` are now `#[non_exhaustive]`, so a
  `match` on one needs a `_` arm.
  ([#65](https://github.com/russellbanks/winget-types/pull/65))
- **Breaking:** the `Manifest` trait is now sealed, so it can't be implemented outside this crate.
  ([#82](https://github.com/russellbanks/winget-types/pull/82))
- **Breaking:** converting an `InstallerType` to a `NestedInstallerType` now fails with
  `TryFromInstallerTypeError` instead of `()`, and an invalid `Moniker` with `MonikerError` instead
  of `TagError`.
  ([#90](https://github.com/russellbanks/winget-types/pull/90),
  [#93](https://github.com/russellbanks/winget-types/pull/93))
- **Breaking:** `as_str` of `Architecture`, `AuthenticationType` and `Scope`, `is_user` and
  `is_machine` of `Scope`, and the methods that return a part of a `ManifestVersion` or
  `MinimumOsVersion` now take `self` instead of `&self`. Calls such as `scope.as_str()` still work,
  but the path `Scope::as_str` now takes a `Scope`.
  ([#84](https://github.com/russellbanks/winget-types/pull/84))
- **Breaking:** the `package-family-name` re-export is now version 4.
  ([#33](https://github.com/russellbanks/winget-types/pull/33))
- The `std` feature is now on by default. Turn off the default features for `no_std`.
  ([#50](https://github.com/russellbanks/winget-types/pull/50))
- Error messages are now lowercase sentences that say what a valid value is.
  ([#22](https://github.com/russellbanks/winget-types/pull/22),
  [#62](https://github.com/russellbanks/winget-types/pull/62))
- `Architecture::from_url` now finds architectures in query parameters, such as `arch=x64`, and next
  to a `+` or a percent-escape. It also recognizes `winarm64`.
  ([#101](https://github.com/russellbanks/winget-types/pull/101))
- `Version` now takes up 24 bytes instead of 224. It's about 13 times faster to parse and about 60
  times faster to clone, but slower to compare.
  ([#43](https://github.com/russellbanks/winget-types/pull/43))

#### Renamed

**Breaking:** these names have changed, but the manifest keys haven't.

| Before | After | PR |
| --- | --- | --- |
| `MinimumOSVersion`, `MinimumOSVersionError` | `MinimumOsVersion`, `MinimumOsVersionError` | [#67](https://github.com/russellbanks/winget-types/pull/67) |
| `UnsupportedOSArchitecture` | `UnsupportedOsArchitecture` | [#67](https://github.com/russellbanks/winget-types/pull/67) |
| `sha_256` and `signature_sha_256` of `Installer` | `sha256` and `signature_sha256` | [#71](https://github.com/russellbanks/winget-types/pull/71) |
| `utils::sha_256` | `utils::sha256` | [#71](https://github.com/russellbanks/winget-types/pull/71) |
| `document_label` and `document_url` of `Documentation` | `label` and `url` | [#85](https://github.com/russellbanks/winget-types/pull/85) |
| `NestedInstallerFiles`, now an alias for a set of them | `NestedInstallerFile` | [#87](https://github.com/russellbanks/winget-types/pull/87) |
| `Scope` of `MicrosoftEntraIdAuthenticationInfo` | `AuthenticationScope` | [#98](https://github.com/russellbanks/winget-types/pull/98) |
| `AuthenticationTypeParseError` | `ParseAuthenticationTypeError` | [#62](https://github.com/russellbanks/winget-types/pull/62) |
| `CapabilityError` | `ParseCapabilityError` | [#62](https://github.com/russellbanks/winget-types/pull/62) |
| `InstallerTypeParseError` | `ParseInstallerTypeError` | [#62](https://github.com/russellbanks/winget-types/pull/62) |
| `PlatformParseError` | `ParsePlatformError` | [#62](https://github.com/russellbanks/winget-types/pull/62) |
| `ScopeParseError` | `ParseScopeError` | [#62](https://github.com/russellbanks/winget-types/pull/62) |
| `UpgradeBehaviorParseError` | `ParseUpgradeBehaviorError` | [#62](https://github.com/russellbanks/winget-types/pull/62) |

### Added

- `InstallerManifest::flatten`, which moves the root values into the installers that inherit them,
  and `or` for `Switches`, `ReturnCodes` and `InstallationMetadata`, which fills in missing values
  from a fallback.
  ([#34](https://github.com/russellbanks/winget-types/pull/34))
- `new` for `Installer`, `InstallerManifest`, `DefaultLocaleManifest`, `LocaleManifest`,
  `InstalledFile` and `NestedInstallerFile`, which takes the values the schema requires, and for
  `Moniker`.
  ([#63](https://github.com/russellbanks/winget-types/pull/63),
  [#64](https://github.com/russellbanks/winget-types/pull/64),
  [#74](https://github.com/russellbanks/winget-types/pull/74),
  [#87](https://github.com/russellbanks/winget-types/pull/87),
  [#93](https://github.com/russellbanks/winget-types/pull/93))
- `Installer::effective_installer_type`, which returns the nested installer type for a ZIP and the
  installer type for anything else.
- **Breaking:** the font extensions `otf`, `ttf`, `fnt`, `ttc` and `otc` in `VALID_FILE_EXTENSIONS`,
  which is now a `[&str; 12]`.
- The capabilities `bluetooth.genericAttributeProfile`, `bluetooth.rfcomm`, `offlineMapsManagement`
  and `systemAIModels`, and the restricted capabilities `childWebContent`, `lpacMedia` and nine that
  start with `isolatedWin32-`.
- `LanguageTag::language`, `LanguageTag::script` and `LanguageTag::region`.
  ([#26](https://github.com/russellbanks/winget-types/pull/26))
- `InstallerReturnCode::to_bits` and `InstallerReturnCode::from_bits`, for the 32-bit DWORD that
  WinGet uses, and conversions from `i64` and `u64` and to `i64`.
  ([#22](https://github.com/russellbanks/winget-types/pull/22))
- `new`, `from_bytes`, `as_bytes` and `FromStr` for `Sha256String`, and conversions to and from
  `[u8; 32]`.
  ([#21](https://github.com/russellbanks/winget-types/pull/21),
  [#40](https://github.com/russellbanks/winget-types/pull/40))
- `as_str` for `InstallerSwitch` and for more of the enums, such as `Platform` and `InstallMode`.
  ([#42](https://github.com/russellbanks/winget-types/pull/42),
  [#44](https://github.com/russellbanks/winget-types/pull/44),
  [#80](https://github.com/russellbanks/winget-types/pull/80))
- `ReturnCodes::MAX_SUCCESS_CODES`, `ReturnCodes::MAX_EXPECTED_RETURN_CODES` and
  `Moniker::MAX_CHAR_LENGTH`.
  ([#72](https://github.com/russellbanks/winget-types/pull/72),
  [#93](https://github.com/russellbanks/winget-types/pull/93))
- `Clone` for every error type, `Copy` for most of them, and missing common traits, such as `Debug`,
  for `DefaultLocaleManifest`, `LocaleManifest`, `Icon` and `IconResolution`.
  ([#99](https://github.com/russellbanks/winget-types/pull/99))
- Re-exports of `compact_str`, `enumset`, `heapless` and `typed_path`, and of public types that
  couldn't be named before, such as `InstalledFile`.
  ([#21](https://github.com/russellbanks/winget-types/pull/21),
  [#24](https://github.com/russellbanks/winget-types/pull/24),
  [#40](https://github.com/russellbanks/winget-types/pull/40),
  [#44](https://github.com/russellbanks/winget-types/pull/44),
  [#46](https://github.com/russellbanks/winget-types/pull/46))
- Documentation for the crate and every public item.
  ([#50](https://github.com/russellbanks/winget-types/pull/50))

### Removed

- **Breaking:** `Default` for `InstallerManifest`, `DefaultLocaleManifest`, `LocaleManifest`,
  `VersionManifest`, `ManifestType`, `Installer`, `PowerShellResource`, `DscV3Resource`,
  `Sha256String`, `PackageIdentifier`, `PackageVersion`, `PackageName`, `Publisher`,
  `ShortDescription` and `ReleaseNotes`, which gave placeholders or invalid values. Use `new`
  instead, such as `..Installer::new(architecture, url, sha256)`, or the `ManifestType` variant you
  need.
  ([#64](https://github.com/russellbanks/winget-types/pull/64),
  [#74](https://github.com/russellbanks/winget-types/pull/74),
  [#75](https://github.com/russellbanks/winget-types/pull/75),
  [#81](https://github.com/russellbanks/winget-types/pull/81))
- **Breaking:** `TryFrom<CompactString>` for `ManifestVersion`, `MinimumOsVersion`, `Sha256String`
  and `Market`. Use `FromStr` instead.
  ([#24](https://github.com/russellbanks/winget-types/pull/24))
- **Breaking:** `ManifestVersionError::NoMajorVersion` and `MinimumOsVersionError::NoVersionParts`,
  which were never returned.
  ([#91](https://github.com/russellbanks/winget-types/pull/91))

### Fixed

- **Breaking:** fix `InstallerSwitch` replacing commas with spaces and merging repeated spaces.
  Commas no longer separate arguments in `iter`, `contains` and `push` either, so write
  `/S /NoRestart` instead of `/S, /NoRestart`.
  ([#52](https://github.com/russellbanks/winget-types/pull/52))
- **Breaking:** fix agreements, documentations and icons being sorted instead of staying in the
  order they're written. Add one with `push` instead of `insert`.
  ([#83](https://github.com/russellbanks/winget-types/pull/83))
- **Breaking:** fix `Sha256String` accepting any string of up to 64 characters. It now needs exactly
  64 hexadecimal characters, and writes them in uppercase.
  ([#21](https://github.com/russellbanks/winget-types/pull/21))
- **Breaking:** fix `PackageIdentifier::new` and `PackageVersion::new` accepting names that Windows
  reserves, such as `CON` and `..`.
  ([#104](https://github.com/russellbanks/winget-types/pull/104))
- **Breaking:** fix `PackageVersion::new` accepting a version that's only whitespace. It now fails
  with `Empty`.
  ([#89](https://github.com/russellbanks/winget-types/pull/89))
- **Breaking:** fix `ManifestVersion` and `MinimumOsVersion` accepting parts with a `+` sign or a
  leading zero, as in `+1.28.0` or `10.0.017763.0`.
  ([#60](https://github.com/russellbanks/winget-types/pull/60))
- **Breaking:** fix `ShortDescription` accepting 2 characters, when the schema requires at least 3.
  ([#56](https://github.com/russellbanks/winget-types/pull/56))
- Fix `Version::closest` and `PackageVersion::closest` skipping nearer versions. The closest to
  `2.0.0` could be `3.0.0` even with `1.9.9` in the list, and `latest` and `unknown` counted as
  version 0.
  ([#105](https://github.com/russellbanks/winget-types/pull/105))
- Fix `Version` hashing `latest` and `unknown` by case, which didn't agree with equality.
  ([#43](https://github.com/russellbanks/winget-types/pull/43))
- Fix a panic in `Architecture::from_url` in debug builds on short file names, such as `a.exe`.
  ([#94](https://github.com/russellbanks/winget-types/pull/94))
- Fix `InstallerManifest::optimize` losing inherited root values when the installers differ, and
  changing manifests that have no installers.
  ([#21](https://github.com/russellbanks/winget-types/pull/21))
- Fix `null` failing to deserialize in fields where the schemas allow it, and empty strings failing
  in optional fields.
  ([#35](https://github.com/russellbanks/winget-types/pull/35),
  [#59](https://github.com/russellbanks/winget-types/pull/59),
  [#96](https://github.com/russellbanks/winget-types/pull/96))
- Fix `Authentication` failing to deserialize without `MicrosoftEntraIdAuthenticationInfo`.
  ([#35](https://github.com/russellbanks/winget-types/pull/35))
- Fix restricted capabilities under `Capabilities`, and unrestricted ones under
  `RestrictedCapabilities`, failing to deserialize. `flatten` and `optimize` move them to the right
  list.
  ([#53](https://github.com/russellbanks/winget-types/pull/53),
  [#78](https://github.com/russellbanks/winget-types/pull/78))
- Fix quoted installer return codes, such as `"3010"`, failing to deserialize.
  ([#58](https://github.com/russellbanks/winget-types/pull/58))
- Fix deserializing from inputs that can't lend out borrowed strings, such as `from_reader` and
  `serde_json::Value`.
  ([#36](https://github.com/russellbanks/winget-types/pull/36))
- Fix `InstallerReturnCode` failing with formats that aren't self-describing.
  ([#22](https://github.com/russellbanks/winget-types/pull/22))
- Fix long release notes failing when their first line has 10,000 characters or more. The first line
  is now kept, up to 10,000 characters.
  ([#95](https://github.com/russellbanks/winget-types/pull/95))
- Fix package identifiers of exactly 128 characters being rejected as too long.
  ([#54](https://github.com/russellbanks/winget-types/pull/54))
- Fix `PackageVersion::new` counting the whitespace around a version towards its maximum length.
  ([#104](https://github.com/russellbanks/winget-types/pull/104))
- Fix `PortableCommandAlias` keeping the whitespace around it.
  ([#89](https://github.com/russellbanks/winget-types/pull/89))
- Fix `Markets::add` returning an error for a market that's already in a full `Markets`.
  ([#72](https://github.com/russellbanks/winget-types/pull/72))
- Fix `Sha256String::hash_from_reader` failing when a read is interrupted.
  ([#102](https://github.com/russellbanks/winget-types/pull/102))

[Unreleased]: https://github.com/russellbanks/winget-types/compare/v0.7.0...HEAD
[0.7.0]: https://github.com/russellbanks/winget-types/compare/v0.6.0...v0.7.0

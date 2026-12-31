#[cfg(feature = "serde")]
mod empty_as_none;
mod generic_manifest;
/// The [`LanguageTag`](crate::LanguageTag) type.
pub mod language_tag;
#[cfg(feature = "serde")]
mod null_as_default;
mod relative_dirs;
mod reserved_name;
#[cfg(feature = "serde")]
mod serde_from_str;
/// The [`Sha256String`](crate::Sha256String) type.
pub mod sha256;
mod version_part;

#[cfg(feature = "serde")]
pub(crate) use empty_as_none::deserialize_empty_as_none;
pub use generic_manifest::GenericManifest;
#[cfg(feature = "serde")]
pub(crate) use null_as_default::deserialize_null_as_default;
pub use relative_dirs::RelativeDir;
pub(crate) use reserved_name::is_reserved_name;
#[cfg(feature = "serde")]
pub(crate) use serde_from_str::deserialize_from_str;
pub(crate) use version_part::{parse_version_part, part_error_reason};

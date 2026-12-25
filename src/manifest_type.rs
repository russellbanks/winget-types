use core::{
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
};

use icu_locale::LanguageIdentifier;

use crate::Manifest;

/// The type of the manifest.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub enum ManifestType {
    #[default]
    Installer,
    DefaultLocale,
    Locale,
    Version,
}

impl ManifestType {
    /// Returns the manifest type as it's written in a manifest, such as `defaultLocale`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Installer => "installer",
            Self::DefaultLocale => "defaultLocale",
            Self::Locale => "locale",
            Self::Version => "version",
        }
    }
}

impl fmt::Display for ManifestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The type of the manifest `M`, which is always [`M::TYPE`](Manifest::TYPE).
///
/// The manifest schema gives each kind of manifest a fixed type, so this has only one value. A
/// manifest with the type of another manifest fails to deserialize.
///
/// # Examples
///
/// ```
/// use winget_types::{LocaleManifest, Manifest, ManifestType, ManifestTypeOf};
///
/// let manifest_type = ManifestTypeOf::<LocaleManifest>::new();
///
/// assert_eq!(format!("{manifest_type:?}"), "Locale");
/// assert_eq!(LocaleManifest::TYPE, ManifestType::Locale);
/// ```
pub struct ManifestTypeOf<M>(PhantomData<fn() -> M>);

impl<M> ManifestTypeOf<M> {
    /// Creates the type of the manifest `M`.
    #[must_use]
    #[inline]
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

// These aren't derived, as that would need `M` to implement each trait too

impl<M> Default for ManifestTypeOf<M> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl<M> Clone for ManifestTypeOf<M> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<M> Copy for ManifestTypeOf<M> {}

impl<M: Manifest> fmt::Debug for ManifestTypeOf<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&M::TYPE, f)
    }
}

impl<M> PartialEq for ManifestTypeOf<M> {
    #[inline]
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<M> Eq for ManifestTypeOf<M> {}

impl<M> PartialOrd for ManifestTypeOf<M> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<M> Ord for ManifestTypeOf<M> {
    #[inline]
    fn cmp(&self, _: &Self) -> Ordering {
        Ordering::Equal
    }
}

impl<M> Hash for ManifestTypeOf<M> {
    #[inline]
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

#[cfg(feature = "serde")]
impl<M: Manifest> serde::Serialize for ManifestTypeOf<M> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        M::TYPE.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, M: Manifest> serde::Deserialize<'de> for ManifestTypeOf<M> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::{
            Deserialize,
            de::{EnumAccess, Error, Visitor, value::EnumAccessDeserializer},
        };

        const VARIANTS: &[&str] = &["installer", "defaultLocale", "locale", "version"];

        /// Checks the type while it's being read, as a deserializer such as YAML's only adds the
        /// key and the line to an error that a visitor returns.
        struct TypeVisitor<M>(PhantomData<fn() -> M>);

        impl<'de, M: Manifest> Visitor<'de> for TypeVisitor<M> {
            type Value = ManifestTypeOf<M>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a manifest type")
            }

            fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<Self::Value, A::Error> {
                let manifest_type = ManifestType::deserialize(EnumAccessDeserializer::new(data))?;

                if manifest_type == M::TYPE {
                    Ok(ManifestTypeOf::new())
                } else {
                    Err(A::Error::custom(format_args!(
                        "manifest type must be {} but is {manifest_type}",
                        M::TYPE
                    )))
                }
            }
        }

        deserializer.deserialize_enum("ManifestType", VARIANTS, TypeVisitor(PhantomData))
    }
}

/// A manifest type that also holds the locale of a locale manifest.
///
/// A package version has one installer manifest and one version manifest, but it can have a
/// locale manifest for each locale, so the locale is needed to tell those apart.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum ManifestTypeWithLocale {
    Installer,
    Locale(LanguageIdentifier),
    Version,
}

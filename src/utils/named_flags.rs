use core::{fmt, marker::PhantomData};

use bitflags::Flags;
use serde::{
    Deserializer, Serializer,
    de::{SeqAccess, Visitor},
    ser::SerializeSeq,
};

use super::VariantSeed;

/// Bit flags that a manifest writes as a list of names, such as `Platform`.
///
/// Implement this with [`named_flags!`], which also implements `Serialize` and `Deserialize`
/// through [`serialize_flags`] and [`deserialize_flags`].
pub(crate) trait NamedFlags: Flags + Copy {
    /// Each flag with its name in a manifest, in the order they're serialized.
    const NAMES: &'static [(Self, &'static str)];

    /// Every name in [`Self::NAMES`], listed as the expected names when a name is unknown.
    const VARIANTS: &'static [&'static str];

    /// What the list holds, shown when the input isn't a list.
    const EXPECTING: &'static str;
}

/// Serializes the flags as a list of their names.
///
/// Bits without a name aren't serialized, and aren't counted in the list's length.
pub(crate) fn serialize_flags<T, S>(flags: &T, serializer: S) -> Result<S::Ok, S::Error>
where
    T: NamedFlags,
    S: Serializer,
{
    let names = || {
        T::NAMES
            .iter()
            .filter(|(flag, _)| flags.contains(*flag))
            .map(|(_, name)| name)
    };

    let mut seq = serializer.serialize_seq(Some(names().count()))?;
    for name in names() {
        seq.serialize_element(name)?;
    }
    seq.end()
}

/// Deserializes a list of names into flags.
pub(crate) fn deserialize_flags<'de, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: NamedFlags,
    D: Deserializer<'de>,
{
    deserializer.deserialize_seq(FlagsVisitor(PhantomData))
}

struct FlagsVisitor<T>(PhantomData<T>);

impl<'de, T: NamedFlags> Visitor<'de> for FlagsVisitor<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(T::EXPECTING)
    }

    fn visit_seq<V>(self, mut seq: V) -> Result<Self::Value, V::Error>
    where
        V: SeqAccess<'de>,
    {
        let seed = VariantSeed::new(T::VARIANTS, |value| {
            T::NAMES
                .iter()
                .find(|(_, name)| *name == value)
                .map(|(flag, _)| *flag)
        });

        let mut flags = T::empty();

        // A repeated value is merged rather than rejected, as with most of the crate's other
        // lists
        while let Some(flag) = seq.next_element_seed(seed)? {
            flags.insert(flag);
        }

        Ok(flags)
    }
}

/// Implements [`NamedFlags`], `Serialize` and `Deserialize` for bit flags from each flag's name in
/// a manifest.
///
/// ```text
/// named_flags!(UnsupportedArguments, "a sequence of unsupported arguments", [
///     LOG => "log",
///     LOCATION => "location",
/// ]);
/// ```
macro_rules! named_flags {
    ($type:ty, $expecting:expr, [$($flag:ident => $name:expr),+ $(,)?]) => {
        impl $crate::utils::NamedFlags for $type {
            const NAMES: &'static [(Self, &'static str)] = &[$((Self::$flag, $name)),+];
            const VARIANTS: &'static [&'static str] = &[$($name),+];
            const EXPECTING: &'static str = $expecting;
        }

        impl ::serde::Serialize for $type {
            fn serialize<S>(&self, serializer: S) -> ::core::result::Result<S::Ok, S::Error>
            where
                S: ::serde::Serializer,
            {
                $crate::utils::serialize_flags(self, serializer)
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $type {
            fn deserialize<D>(deserializer: D) -> ::core::result::Result<Self, D::Error>
            where
                D: ::serde::Deserializer<'de>,
            {
                $crate::utils::deserialize_flags(deserializer)
            }
        }
    };
}

pub(crate) use named_flags;

use core::fmt;

use serde::de::{self, DeserializeSeed, Deserializer, Visitor};

/// Deserializes one of a fixed set of names into `T`.
///
/// Unlike deserializing a `&str`, this accepts a string of any lifetime, so it works with
/// deserializers that can't lend out strings borrowed from their input, such as one reading from
/// an `io::Read`.
pub(crate) struct VariantSeed<T> {
    variants: &'static [&'static str],
    parse: fn(&str) -> Option<T>,
}

impl<T> VariantSeed<T> {
    /// Creates a seed that gives `parse` each name to look up. A name `parse` returns `None` for
    /// is reported as an unknown variant, with `variants` listed as the expected names.
    pub(crate) const fn new(
        variants: &'static [&'static str],
        parse: fn(&str) -> Option<T>,
    ) -> Self {
        Self { variants, parse }
    }
}

// Not derived, as deriving would require `T: Clone` and `T: Copy`
impl<T> Clone for VariantSeed<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for VariantSeed<T> {}

impl<'de, T> DeserializeSeed<'de> for VariantSeed<T> {
    type Value = T;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_str(VariantVisitor(self))
    }
}

struct VariantVisitor<T>(VariantSeed<T>);

impl<T> Visitor<'_> for VariantVisitor<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a string")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        (self.0.parse)(value).ok_or_else(|| E::unknown_variant(value, self.0.variants))
    }

    fn visit_bytes<E: de::Error>(self, value: &[u8]) -> Result<Self::Value, E> {
        let value = core::str::from_utf8(value)
            .map_err(|_| E::invalid_value(de::Unexpected::Bytes(value), &self))?;
        self.visit_str(value)
    }
}

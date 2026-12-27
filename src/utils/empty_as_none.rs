use alloc::string::String;
use core::{fmt, marker::PhantomData};

use serde::de::{
    self, Deserialize, Deserializer, Visitor,
    value::{BorrowedStrDeserializer, StrDeserializer, StringDeserializer},
};

/// Deserializes an optional value that's written as a string, or `None` if the string is empty.
///
/// WinGet reads every empty YAML value as `null`, whether or not it's quoted, so a manifest with
/// `ReleaseNotes: ""` is the same to WinGet as one without `ReleaseNotes`. Use this together with
/// `#[serde(default)]` on optional fields whose value is a string.
pub(crate) fn deserialize_empty_as_none<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    deserializer.deserialize_option(OptionVisitor(PhantomData))
}

struct OptionVisitor<T>(PhantomData<T>);

impl<'de, T> Visitor<'de> for OptionVisitor<T>
where
    T: Deserialize<'de>,
{
    type Value = Option<T>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a string or null")
    }

    fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_str(NonEmptyVisitor(PhantomData))
    }
}

struct NonEmptyVisitor<T>(PhantomData<T>);

impl<'de, T> Visitor<'de> for NonEmptyVisitor<T>
where
    T: Deserialize<'de>,
{
    type Value = Option<T>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a string")
    }

    fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
        Str::Borrowed(value).deserialize_non_empty()
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        Str::Transient(value).deserialize_non_empty()
    }

    fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
        Str::Owned(value).deserialize_non_empty()
    }
}

/// A string as the deserializer gave it, so that a borrowed string stays borrowed.
enum Str<'a, 'de> {
    Borrowed(&'de str),
    Transient(&'a str),
    Owned(String),
}

impl<'de> Str<'_, 'de> {
    #[expect(
        clippy::match_same_arms,
        reason = "Arms whose strings have different lifetimes can't be merged"
    )]
    fn as_str(&self) -> &str {
        match self {
            Self::Borrowed(value) => value,
            Self::Transient(value) => value,
            Self::Owned(value) => value,
        }
    }

    /// Deserializes the string into `T`, or returns `None` if it's empty.
    fn deserialize_non_empty<T, E>(self) -> Result<Option<T>, E>
    where
        T: Deserialize<'de>,
        E: de::Error,
    {
        if self.as_str().is_empty() {
            return Ok(None);
        }

        T::deserialize(NonEmptyStr {
            value: self,
            error: PhantomData,
        })
        .map(Some)
    }
}

/// A deserializer for a non-empty string.
///
/// This differs from serde's string deserializers in passing itself to newtype structs, such as
/// `CustomSwitch`, rather than failing because a string isn't a newtype struct.
struct NonEmptyStr<'a, 'de, E> {
    value: Str<'a, 'de>,
    error: PhantomData<E>,
}

impl<'de, E: de::Error> Deserializer<'de> for NonEmptyStr<'_, 'de, E> {
    type Error = E;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, E> {
        match self.value {
            Str::Borrowed(value) => visitor.visit_borrowed_str(value),
            Str::Transient(value) => visitor.visit_str(value),
            Str::Owned(value) => visitor.visit_string(value),
        }
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, E> {
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, E> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, E> {
        match self.value {
            Str::Borrowed(value) => {
                BorrowedStrDeserializer::new(value).deserialize_enum(name, variants, visitor)
            }
            Str::Transient(value) => {
                StrDeserializer::new(value).deserialize_enum(name, variants, visitor)
            }
            Str::Owned(value) => {
                StringDeserializer::new(value).deserialize_enum(name, variants, visitor)
            }
        }
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf unit
        unit_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}

#[cfg(test)]
mod tests {
    use compact_str::CompactString;
    use rstest::rstest;

    use crate::installer::switches::CustomSwitch;

    #[derive(Debug, Default, PartialEq, serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Fields {
        #[serde(default, deserialize_with = "super::deserialize_empty_as_none")]
        text: Option<CompactString>,
        #[serde(default, deserialize_with = "super::deserialize_empty_as_none")]
        switch: Option<CustomSwitch>,
    }

    #[rstest]
    #[case("{}")]
    #[case("Text: ~\nSwitch: ~")]
    #[case("Text: \"\"\nSwitch: \"\"")]
    #[case("Text: ''\nSwitch: ''")]
    fn empty_or_missing_is_none(#[case] yaml: &str) {
        assert_eq!(
            serde_yaml::from_str::<Fields>(yaml).unwrap(),
            Fields::default()
        );
    }

    #[test]
    fn borrowed() {
        let fields = serde_yaml::from_str::<Fields>("Text: App\nSwitch: /S").unwrap();
        assert_eq!(fields.text.as_deref(), Some("App"));
        assert_eq!(
            fields.switch.as_ref().map(|switch| switch.as_str()),
            Some("/S")
        );
    }

    #[test]
    fn escaped() {
        let fields = serde_yaml::from_str::<Fields>(r#"Text: "\x41pp""#).unwrap();
        assert_eq!(fields.text.as_deref(), Some("App"));
    }

    #[cfg(feature = "std")]
    #[test]
    fn from_reader() {
        let fields =
            serde_yaml::from_reader::<_, Fields>("Text: App\nSwitch: /S".as_bytes()).unwrap();
        assert_eq!(fields.text.as_deref(), Some("App"));
        assert_eq!(
            fields.switch.as_ref().map(|switch| switch.as_str()),
            Some("/S")
        );
    }

    #[test]
    fn invalid_value_errors() {
        // A switch can't be longer than 2048 characters
        let yaml = alloc::format!("Switch: {}", "a".repeat(2049));
        assert!(serde_yaml::from_str::<Fields>(&yaml).is_err());
    }
}

use serde::{Deserialize, Deserializer};

/// Deserializes `T`, or its default value if the input is `null`.
///
/// The WinGet schemas allow `null` in place of many lists, objects and booleans, which WinGet
/// treats the same as leaving the field out. Use this together with `#[serde(default)]` on fields
/// whose type has no `None` of its own to represent that.
pub(crate) fn deserialize_null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Option::<T>::deserialize(deserializer).map(Option::unwrap_or_default)
}

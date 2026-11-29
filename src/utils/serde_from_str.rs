use core::{fmt, marker::PhantomData, str::FromStr};

use serde::de::{self, Deserializer, Visitor};

/// Deserializes a string into `T` through its [`FromStr`] implementation without allocating an
/// intermediate owned string.
///
/// Borrowed and transient strings are parsed in place, while owned strings handed over by the
/// deserializer (for example, YAML scalars containing escape sequences) are parsed and dropped.
pub(crate) fn deserialize_from_str<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr,
    T::Err: fmt::Display,
{
    deserializer.deserialize_str(FromStrVisitor(PhantomData))
}

struct FromStrVisitor<T>(PhantomData<T>);

impl<T> Visitor<'_> for FromStrVisitor<T>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a string")
    }

    #[inline]
    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        value.parse().map_err(E::custom)
    }

    fn visit_bytes<E: de::Error>(self, value: &[u8]) -> Result<Self::Value, E> {
        let value = core::str::from_utf8(value)
            .map_err(|_| E::invalid_value(de::Unexpected::Bytes(value), &self))?;
        self.visit_str(value)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        ManifestVersion, Sha256String,
        installer::{Market, MinimumOSVersion},
        url::DecodedUrl,
    };

    const SHA256: &str = "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF";

    #[test]
    fn plain_scalars() {
        assert_eq!(
            serde_yaml::from_str::<ManifestVersion>("1.10.0").unwrap(),
            ManifestVersion::new(1, 10, 0)
        );
        assert_eq!(
            serde_yaml::from_str::<MinimumOSVersion>("10.0.17763.0").unwrap(),
            "10.0.17763.0".parse::<MinimumOSVersion>().unwrap()
        );
        assert_eq!(
            serde_yaml::from_str::<Market>("US").unwrap(),
            "US".parse::<Market>().unwrap()
        );
        assert_eq!(
            serde_yaml::from_str::<Sha256String>(SHA256).unwrap(),
            SHA256.parse::<Sha256String>().unwrap()
        );
    }

    #[test]
    fn escaped_scalars() {
        assert_eq!(
            serde_yaml::from_str::<ManifestVersion>(r#""\x31.10.0""#).unwrap(),
            ManifestVersion::new(1, 10, 0)
        );
        assert_eq!(
            serde_yaml::from_str::<DecodedUrl>(r#""https://example.com/my\x61pp.exe""#).unwrap(),
            "https://example.com/myapp.exe"
                .parse::<DecodedUrl>()
                .unwrap()
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn from_reader() {
        assert_eq!(
            serde_yaml::from_reader::<_, ManifestVersion>("1.10.0".as_bytes()).unwrap(),
            ManifestVersion::new(1, 10, 0)
        );
    }

    #[test]
    fn invalid_values_error() {
        assert!(serde_yaml::from_str::<ManifestVersion>("1.10").is_err());
        assert!(serde_yaml::from_str::<Market>("USA").is_err());
        assert!(serde_yaml::from_str::<DecodedUrl>("not a url").is_err());
    }
}

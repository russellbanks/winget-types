use core::{
    borrow::Borrow,
    fmt,
    hash::{Hash, Hasher},
    str::FromStr,
};

pub use markets::{Markets, MarketsError};
use thiserror::Error;

use crate::BoundedSet;

mod markets;

/// A market, as 2 ASCII uppercase characters such as `US`.
///
/// It's stored inline, so a `Market` is `Copy` and never allocates.
// Comparing the bytes orders markets as their strings would be ordered, which `Borrow<str>` needs
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
#[repr(transparent)]
pub struct Market([u8; Market::LEN]);

/// A set of up to 256 [`Market`]s, the most that a [`Markets`] can have.
pub type MarketSet = BoundedSet<Market, 256>;

/// The error returned when a value isn't a valid [`Market`].
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[error("market must have exactly {} uppercase ASCII letters", Market::LEN)]
#[non_exhaustive]
pub enum MarketError {
    InvalidLength,
    InvalidCharacter,
}

impl Market {
    const LEN: usize = 2;

    /// Creates a new `Market` if the value has exactly 2 ASCII uppercase characters.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the value is not exactly 2 ASCII characters.
    pub fn new<T: AsRef<str>>(market: T) -> Result<Self, MarketError> {
        let market = <[u8; Self::LEN]>::try_from(market.as_ref().as_bytes())
            .map_err(|_| MarketError::InvalidLength)?;

        if !market.iter().all(u8::is_ascii_uppercase) {
            return Err(MarketError::InvalidCharacter);
        }

        Ok(Self(market))
    }

    /// Create a new `Market` without checking whether the value has exactly 2 ASCII uppercase
    /// characters. This results in undefined behaviour if the value is not exactly 2 ASCII
    /// uppercase characters.
    ///
    /// # Safety
    ///
    /// The value must be exactly 2 ASCII uppercase characters.
    pub unsafe fn new_unchecked<T: AsRef<str>>(market: T) -> Self {
        Self(unsafe { <[u8; Self::LEN]>::try_from(market.as_ref().as_bytes()).unwrap_unchecked() })
    }

    /// Extracts a string slice containing the entire `Market`.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::Market;
    ///
    /// let market = Market::new("US").unwrap();
    ///
    /// assert_eq!("US", market.as_str())
    /// ```
    #[must_use]
    #[inline]
    pub const fn as_str(&self) -> &str {
        // SAFETY: a `Market` only holds ASCII uppercase characters, which are valid UTF-8
        unsafe { core::str::from_utf8_unchecked(&self.0) }
    }
}

impl fmt::Debug for Market {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Market").field(&self.as_str()).finish()
    }
}

// Hashed as a `str`, as `Borrow<str>` requires
impl Hash for Market {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl AsRef<str> for Market {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Borrow<str> for Market {
    #[inline]
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Market {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Market {
    type Err = MarketError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Market {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Market {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        crate::utils::deserialize_from_str(deserializer)
    }
}

#[cfg(test)]
mod tests {
    use core::hash::BuildHasher;

    use rstest::rstest;
    use rustc_hash::FxBuildHasher;

    use super::{Market, MarketError};

    #[test]
    fn size() {
        assert_eq!(size_of::<Market>(), 2);
    }

    #[rstest]
    #[case::empty("", MarketError::InvalidLength)]
    #[case::too_short("U", MarketError::InvalidLength)]
    #[case::too_long("USA", MarketError::InvalidLength)]
    #[case::lowercase("us", MarketError::InvalidCharacter)]
    #[case::digit("U1", MarketError::InvalidCharacter)]
    // 2 bytes, but 1 character
    #[case::non_ascii("é", MarketError::InvalidCharacter)]
    fn invalid(#[case] market: &str, #[case] error: MarketError) {
        assert_eq!(Market::new(market), Err(error));
    }

    #[test]
    fn as_str() {
        assert_eq!(Market::new("US").unwrap().as_str(), "US");
    }

    #[test]
    fn debug() {
        assert_eq!(
            alloc::format!("{:?}", Market::new("US").unwrap()),
            r#"Market("US")"#
        );
    }

    #[test]
    fn ordered_as_str() {
        assert!(Market::new("GB").unwrap() < Market::new("US").unwrap());
        assert!(Market::new("UA").unwrap() < Market::new("US").unwrap());
    }

    #[test]
    fn hashed_as_str() {
        let hasher = FxBuildHasher;
        assert_eq!(
            hasher.hash_one(Market::new("US").unwrap()),
            hasher.hash_one("US")
        );
    }
}

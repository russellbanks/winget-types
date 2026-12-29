use core::{fmt, str::FromStr};

use heapless::String;
use sha2::{Sha256, digest::Output};
use thiserror::Error;

/// The number of bytes in a SHA-256 hash.
const DIGEST_LEN: usize = 256 / u8::BITS as usize;

/// The number of hexadecimal characters in a SHA-256 hash, as each byte takes 2.
const SHA256_LEN: usize = DIGEST_LEN * 2;

/// A SHA-256 hash, written in a manifest as 64 uppercase hexadecimal characters.
///
/// It's stored as the 32 bytes of the hash, so a `Sha256String` is `Copy` and never allocates.
/// Use [`to_hex`] or [`Display`] for its text.
///
/// [`to_hex`]: Self::to_hex
/// [`Display`]: fmt::Display
// Uppercase hexadecimal sorts as the bytes it encodes do, so ordering is the same as by the text
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Sha256String([u8; DIGEST_LEN]);

/// The error returned when a value isn't a valid [`Sha256String`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[non_exhaustive]
pub enum Sha256StringError {
    #[error("SHA-256 hash must have exactly {SHA256_LEN} characters but has {_0}")]
    InvalidLength(usize),
    #[error("SHA-256 hash contains non-hexadecimal character {_0:?}")]
    InvalidCharacter(char),
}

impl Sha256String {
    /// Creates a new `Sha256String` from a string of 64 hexadecimal characters.
    ///
    /// Uppercase and lowercase hexadecimal characters are both accepted.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the value contains a non-hexadecimal character or is not exactly 64
    /// characters long.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::Sha256String;
    /// # use winget_types::Sha256StringError;
    ///
    /// # fn main() -> Result<(), Sha256StringError> {
    /// let hash = Sha256String::new(
    ///     "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    /// )?;
    ///
    /// assert_eq!(
    ///     hash.to_hex(),
    ///     "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
    /// );
    /// # Ok(())
    /// # }
    /// ```
    pub fn new<T: AsRef<str>>(hash: T) -> Result<Self, Sha256StringError> {
        let hash = hash.as_ref();

        if let Some(bytes) = decode(hash.as_bytes()) {
            return Ok(Self(bytes));
        }

        // Only an invalid value gets this far, so it's searched again to say what's wrong with it.
        // A non-hexadecimal character is reported before a wrong length.
        if let Some(invalid) = hash.chars().find(|char| !char.is_ascii_hexdigit()) {
            return Err(Sha256StringError::InvalidCharacter(invalid));
        }

        // Every character is ASCII at this point, so the byte length is the character length
        Err(Sha256StringError::InvalidLength(hash.len()))
    }

    /// Creates a `Sha256String` from the 32 bytes of a SHA-256 hash.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::Sha256String;
    ///
    /// let hash = Sha256String::from_bytes([0xAB; 32]);
    ///
    /// assert_eq!(hash.as_bytes(), &[0xAB; 32]);
    /// assert!(hash.to_hex().starts_with("ABAB"));
    /// ```
    #[must_use]
    #[inline]
    pub const fn from_bytes(bytes: [u8; DIGEST_LEN]) -> Self {
        Self(bytes)
    }

    /// Creates a `Sha256String` from a Sha256 digest.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::{sha2::{Digest, Sha256}, Sha256String};
    ///
    /// // Digest some data manually
    /// let sha256_digest = Sha256::digest("abc");
    ///
    /// assert_eq!(
    ///     Sha256String::from_digest(&sha256_digest).to_hex(),
    ///     "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
    /// );
    /// ```
    #[must_use]
    #[inline]
    pub fn from_digest(digest: &Output<Sha256>) -> Self {
        let mut bytes = [0; DIGEST_LEN];
        bytes.copy_from_slice(digest);
        Self(bytes)
    }

    /// Creates a `Sha256String` by hashing data from a reader.
    ///
    /// The data is read in chunks, so it isn't all held in memory at once.
    ///
    /// # Errors
    ///
    /// Returns any `Err` from [`io::read`], other than [`Interrupted`], which is retried.
    ///
    /// # Examples
    ///
    /// [`File`]s implement `Read`:
    ///
    /// [`File`]: std::fs::File
    /// [`io::read`]: std::io::Read::read
    /// [`Interrupted`]: std::io::ErrorKind::Interrupted
    ///
    /// ```no_run
    /// use std::io;
    /// use std::fs::File;
    ///
    /// use winget_types::Sha256String;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut f = File::open("foo.txt")?;
    ///
    ///     let sha256_string = Sha256String::hash_from_reader(f)?;
    ///
    ///     println!("File SHA256 hash: {sha256_string}");
    ///     Ok(())
    /// }
    /// ```
    #[cfg(feature = "std")]
    pub fn hash_from_reader<R: std::io::Read>(mut reader: R) -> std::io::Result<Self> {
        use digest_io::IoWrapper;
        use sha2::Digest;

        let mut hasher = IoWrapper(Sha256::new());
        std::io::copy(&mut reader, &mut hasher)?;

        Ok(Self::from_digest(&hasher.0.finalize()))
    }

    /// Returns the 32 bytes of the hash.
    #[must_use]
    #[inline]
    pub const fn as_bytes(&self) -> &[u8; DIGEST_LEN] {
        &self.0
    }

    /// Returns the hash as 64 uppercase hexadecimal characters, in a string on the stack.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::Sha256String;
    ///
    /// let hash = Sha256String::from_bytes([0; 32]);
    ///
    /// assert_eq!(hash.to_hex(), "0".repeat(64).as_str());
    /// ```
    #[must_use]
    // Written as a number so the docs show it
    pub fn to_hex(self) -> String<64> {
        let mut hex = String::new();
        // A `String` of `SHA256_LEN` bytes always has room for the hexadecimal characters
        let _ = hex.push_str(self.encode(&mut [0; SHA256_LEN]));
        hex
    }

    /// Writes the hash as uppercase hexadecimal characters into `buffer`.
    fn encode<'buffer>(&self, buffer: &'buffer mut [u8; SHA256_LEN]) -> &'buffer str {
        /// Returns the uppercase hexadecimal digit for a value from 0 to 15.
        const fn digit(nibble: u8) -> u8 {
            // `9 - nibble` wraps around to 128 or more when the nibble is a letter, which then
            // adds the 7 characters between `9` and `A`
            nibble + b'0' + (9_u8.wrapping_sub(nibble) >> 7) * (b'A' - b'9' - 1)
        }

        for (pair, byte) in buffer.as_chunks_mut::<2>().0.iter_mut().zip(self.0) {
            *pair = [digit(byte >> 4), digit(byte & 0xF)];
        }

        // SAFETY: every byte of the buffer has been set to an ASCII hexadecimal digit
        unsafe { core::str::from_utf8_unchecked(buffer) }
    }
}

/// Decodes 64 hexadecimal characters of either case into the bytes they encode.
///
/// Returns `None` if the value isn't exactly 64 hexadecimal characters.
fn decode(hex: &[u8]) -> Option<[u8; DIGEST_LEN]> {
    const fn digit(char: u8) -> Option<u8> {
        match char {
            b'0'..=b'9' => Some(char - b'0'),
            b'A'..=b'F' => Some(char - b'A' + 10),
            b'a'..=b'f' => Some(char - b'a' + 10),
            _ => None,
        }
    }

    if hex.len() != SHA256_LEN {
        return None;
    }

    let mut bytes = [0; DIGEST_LEN];
    for (byte, &[high, low]) in bytes.iter_mut().zip(hex.as_chunks::<2>().0) {
        *byte = digit(high)? << 4 | digit(low)?;
    }

    Some(bytes)
}

impl From<[u8; DIGEST_LEN]> for Sha256String {
    #[inline]
    fn from(bytes: [u8; DIGEST_LEN]) -> Self {
        Self::from_bytes(bytes)
    }
}

impl From<Sha256String> for [u8; DIGEST_LEN] {
    #[inline]
    fn from(hash: Sha256String) -> Self {
        hash.0
    }
}

impl FromStr for Sha256String {
    type Err = Sha256StringError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Sha256String {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.encode(&mut [0; SHA256_LEN]))
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Sha256String {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        crate::utils::deserialize_from_str(deserializer)
    }
}

impl fmt::Debug for Sha256String {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Sha256String")
            .field(&self.encode(&mut [0; SHA256_LEN]))
            .finish()
    }
}

impl fmt::Display for Sha256String {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.encode(&mut [0; SHA256_LEN]))
    }
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use rstest::rstest;

    use super::Sha256String;

    const VALID: &str = "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD";

    #[rstest]
    #[case::too_short("abc")]
    #[case::empty("''")]
    #[case::non_hex("ZZ7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD")]
    #[case::one_short("A7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD")]
    fn deserialize_rejects_invalid(#[case] input: &str) {
        assert!(serde_yaml::from_str::<Sha256String>(input).is_err());
    }

    #[test]
    fn deserialize_normalizes_lowercase_to_uppercase() {
        let hash = serde_yaml::from_str::<Sha256String>(&VALID.to_ascii_lowercase()).unwrap();
        assert_eq!(hash.to_hex(), VALID);
    }

    #[test]
    fn serialize_round_trip() {
        let hash = serde_yaml::from_str::<Sha256String>(VALID).unwrap();
        assert_eq!(serde_yaml::to_string(&hash).unwrap().trim_end(), VALID);
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;

    use super::{DIGEST_LEN, SHA256_LEN, Sha256String, Sha256StringError};

    const VALID: &str = "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD";

    #[test]
    fn parse_valid_uppercase() {
        assert_eq!(VALID.parse::<Sha256String>().unwrap().to_hex(), VALID);
    }

    #[test]
    fn parse_normalizes_lowercase() {
        let hash = Sha256String::new(VALID.to_ascii_lowercase()).unwrap();
        assert_eq!(hash.to_hex(), VALID);
    }

    #[test]
    fn parse_wrong_length() {
        assert_eq!(
            "ABC".parse::<Sha256String>(),
            Err(Sha256StringError::InvalidLength(3))
        );
        assert_eq!(
            "A".repeat(SHA256_LEN + 1).parse::<Sha256String>(),
            Err(Sha256StringError::InvalidLength(SHA256_LEN + 1))
        );
    }

    #[test]
    fn parse_non_hex_character() {
        let input = VALID.replacen('B', "G", 1);
        assert_eq!(
            input.parse::<Sha256String>(),
            Err(Sha256StringError::InvalidCharacter('G'))
        );
    }

    #[test]
    fn parse_multibyte_character_reports_char_not_byte_length() {
        // 63 ASCII hex chars + one 2-byte char = 65 bytes but 64 chars
        let input = format!("{}é", &VALID[..SHA256_LEN - 1]);
        assert_eq!(
            input.parse::<Sha256String>(),
            Err(Sha256StringError::InvalidCharacter('é'))
        );
    }

    #[test]
    fn size() {
        assert_eq!(size_of::<Sha256String>(), DIGEST_LEN);
    }

    #[test]
    fn parse_stores_bytes() {
        let hash = VALID.parse::<Sha256String>().unwrap();
        assert_eq!(&hash.as_bytes()[..4], &[0xBA, 0x78, 0x16, 0xBF]);
    }

    #[test]
    fn from_digest_matches_parse() {
        use sha2::{Digest, Sha256};

        assert_eq!(
            Sha256String::from_digest(&Sha256::digest("abc")),
            VALID.parse::<Sha256String>().unwrap()
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn hash_from_reader_retries_an_interrupted_read() {
        use std::io::{ErrorKind, Read, Result};

        /// Fails the first read as interrupted, then has nothing to read.
        struct InterruptOnce(bool);

        impl Read for InterruptOnce {
            fn read(&mut self, _buffer: &mut [u8]) -> Result<usize> {
                if core::mem::replace(&mut self.0, true) {
                    Ok(0)
                } else {
                    Err(ErrorKind::Interrupted.into())
                }
            }
        }

        let reader = (&b"a"[..]).chain(InterruptOnce(false)).chain(&b"bc"[..]);

        assert_eq!(
            Sha256String::hash_from_reader(reader).unwrap(),
            VALID.parse::<Sha256String>().unwrap()
        );
    }

    #[test]
    fn bytes_round_trip() {
        let bytes = [0x5A; DIGEST_LEN];
        assert_eq!(<[u8; DIGEST_LEN]>::from(Sha256String::from(bytes)), bytes);
    }

    #[test]
    fn display_and_debug() {
        let hash = VALID.parse::<Sha256String>().unwrap();
        assert_eq!(format!("{hash}"), VALID);
        assert_eq!(format!("{hash:?}"), format!("Sha256String({VALID:?})"));
        // Display pads as a string would
        assert_eq!(format!("{hash:>66}"), format!("  {VALID}"));
    }

    #[test]
    fn encodes_every_digit() {
        let hash = Sha256String::from_bytes(
            [0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF]
                .repeat(DIGEST_LEN / 8)
                .try_into()
                .unwrap(),
        );
        assert_eq!(hash.to_hex(), "0123456789ABCDEF".repeat(4).as_str());
    }

    #[test]
    fn every_byte_round_trips() {
        for byte in u8::MIN..=u8::MAX {
            let hash = Sha256String::from_bytes([byte; DIGEST_LEN]);
            assert_eq!(hash.to_hex().parse::<Sha256String>(), Ok(hash));
            assert_eq!(
                hash.to_hex().to_ascii_lowercase().parse::<Sha256String>(),
                Ok(hash)
            );
        }
    }

    #[test]
    fn ordered_as_hex() {
        let low = Sha256String::from_bytes([0x09; DIGEST_LEN]);
        let high = Sha256String::from_bytes([0x0A; DIGEST_LEN]);
        assert!(low < high);
        assert!(low.to_hex() < high.to_hex());
    }
}

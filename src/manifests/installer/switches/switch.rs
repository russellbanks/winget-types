use core::{fmt, iter::FusedIterator, str::FromStr};

use compact_str::CompactString;
use thiserror::Error;

/// The arguments passed to an installer for one kind of switch, of at most `N` characters.
///
/// Commas and spaces both separate arguments when a switch is parsed or pushed to, and empty
/// arguments are dropped. The arguments are stored as one string separated by single spaces, so a
/// switch takes no more room than a [`CompactString`], and short switches don't allocate.
///
/// # Examples
///
/// ```
/// use winget_types::installer::switches::SilentSwitch;
///
/// let switch = "/ALLUSERS, /NoRestart".parse::<SilentSwitch>().unwrap();
///
/// assert_eq!(switch.as_str(), "/ALLUSERS /NoRestart");
/// assert_eq!(switch.iter().collect::<Vec<_>>(), ["/ALLUSERS", "/NoRestart"]);
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(transparent)]
pub struct InstallerSwitch<const N: usize>(CompactString);

/// The character stored between arguments.
const SEPARATOR: char = ' ';

/// The error returned when a value isn't a valid [`InstallerSwitch`].
#[derive(Debug, Error, Eq, PartialEq)]
pub enum SwitchError<const N: usize> {
    #[error("Switch cannot be empty")]
    Empty,
    #[error("Switch cannot be more than {N} characters long")]
    TooLong,
}

impl<const N: usize> InstallerSwitch<N> {
    /// The maximum number of characters in the switch.
    pub const MAX_CHAR_LENGTH: usize = N;

    const DELIMITERS: [char; 2] = [',', SEPARATOR];

    /// Appends the arguments in `other` to the end of this switch.
    ///
    /// Commas and spaces separate the arguments in `other`, as they do when parsing a switch. The
    /// maximum length isn't checked.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::switches::SilentSwitch;
    ///
    /// let mut switch = "/S".parse::<SilentSwitch>().unwrap();
    /// switch.push("/NoRestart, /NoCancel");
    ///
    /// assert_eq!(switch.as_str(), "/S /NoRestart /NoCancel");
    /// ```
    pub fn push<S: AsRef<str>>(&mut self, other: S) {
        for argument in other
            .as_ref()
            .split(Self::DELIMITERS)
            .filter(|argument| !argument.is_empty())
        {
            if !self.0.is_empty() {
                self.0.push(SEPARATOR);
            }
            self.0.push_str(argument);
        }
    }

    /// Returns `true` if any argument of this switch is `other`, ignoring ASCII case.
    pub fn contains<S: AsRef<str>>(&self, other: S) -> bool {
        self.iter()
            .any(|argument| argument.eq_ignore_ascii_case(other.as_ref()))
    }

    /// Returns `true` if this switch has no arguments.
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Extracts a string slice of the arguments, separated by single spaces.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Returns an iterator over the arguments of this switch.
    #[inline]
    pub fn iter(&self) -> Iter<'_> {
        // The arguments never end in a separator, so this yields nothing for an empty switch,
        // where `split` would yield an empty string
        Iter(self.0.split_terminator(SEPARATOR))
    }
}

impl<const N: usize> fmt::Display for InstallerSwitch<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl<const N: usize> FromStr for InstallerSwitch<N> {
    type Err = SwitchError<N>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            Err(SwitchError::Empty)
        } else if s.chars().count() > N {
            Err(SwitchError::TooLong)
        } else {
            let mut switch = Self(CompactString::with_capacity(s.len()));
            switch.push(s);
            Ok(switch)
        }
    }
}

impl<'switch, const N: usize> IntoIterator for &'switch InstallerSwitch<N> {
    type Item = &'switch str;

    type IntoIter = Iter<'switch>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// An iterator over the arguments of an [`InstallerSwitch`].
///
/// This is created by [`InstallerSwitch::iter`].
#[derive(Clone, Debug)]
pub struct Iter<'switch>(core::str::SplitTerminator<'switch, char>);

impl<'switch> Iterator for Iter<'switch> {
    type Item = &'switch str;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

impl DoubleEndedIterator for Iter<'_> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        self.0.next_back()
    }
}

impl FusedIterator for Iter<'_> {}

#[cfg(feature = "serde")]
impl<const N: usize> serde::Serialize for InstallerSwitch<N> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl<'de, const N: usize> serde::Deserialize<'de> for InstallerSwitch<N> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Helper<S>(core::marker::PhantomData<S>);

        impl<S> serde::de::Visitor<'_> for Helper<S>
        where
            S: FromStr,
            <S as FromStr>::Err: fmt::Display,
        {
            type Value = S;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a string")
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                value.parse::<Self::Value>().map_err(E::custom)
            }

            fn visit_bytes<E>(self, value: &[u8]) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                let utf8 = core::str::from_utf8(value).map_err(E::custom)?;
                self.visit_str(utf8)
            }
        }

        deserializer.deserialize_str(Helper(core::marker::PhantomData))
    }
}

#[cfg(test)]
mod tests {
    use alloc::{format, string::ToString, vec::Vec};

    use compact_str::CompactString;

    use crate::installer::switches::{
        Switches, custom::CustomSwitch, log::LogSwitch, switch::SwitchError,
    };

    #[test]
    fn empty_custom_switch() {
        assert_eq!("".parse::<LogSwitch>().err().unwrap(), SwitchError::Empty);
    }

    #[test]
    fn unicode_custom_switch_max_length() {
        let custom_switch = "🦀".repeat(LogSwitch::MAX_CHAR_LENGTH);

        // Ensure that it's character length that's being checked and not byte or UTF-16 length
        assert!(custom_switch.len() > LogSwitch::MAX_CHAR_LENGTH);
        assert!(custom_switch.encode_utf16().count() > LogSwitch::MAX_CHAR_LENGTH);
        assert_eq!(custom_switch.chars().count(), LogSwitch::MAX_CHAR_LENGTH);
        assert!(custom_switch.parse::<LogSwitch>().is_ok());
    }

    #[test]
    fn custom_switch_too_long() {
        let custom_switch = "a".repeat(LogSwitch::MAX_CHAR_LENGTH + 1);

        assert_eq!(
            custom_switch.parse::<LogSwitch>().err(),
            Some(SwitchError::TooLong)
        );
    }

    #[test]
    fn delimited_custom_switches_internal_representation() {
        const SWITCHES: [&str; 2] = ["/ALLUSERS", "/NoRestart"];

        for delimited in [SWITCHES.join(" "), SWITCHES.join(", ")] {
            let switch = delimited.parse::<LogSwitch>().unwrap();

            assert_eq!(switch.0, "/ALLUSERS /NoRestart");
            assert_eq!(switch.iter().collect::<Vec<_>>(), SWITCHES);
        }
    }

    #[test]
    fn custom_switch_to_string() {
        const CUSTOM_SWITCH: &str = "/ALLUSERS, /NoRestart, , -NoRestart";

        assert_eq!(
            CUSTOM_SWITCH.parse::<LogSwitch>().unwrap().to_string(),
            "/ALLUSERS /NoRestart -NoRestart"
        );
    }

    #[test]
    fn only_delimiters_is_empty() {
        let switch = " , ,".parse::<LogSwitch>().unwrap();

        assert!(switch.is_empty());
        assert_eq!(switch.iter().next(), None);
    }

    #[test]
    fn iterate_backwards() {
        let switch = "/a /b /c".parse::<LogSwitch>().unwrap();

        assert_eq!(switch.iter().rev().collect::<Vec<_>>(), ["/c", "/b", "/a"]);
    }

    #[test]
    fn custom_switch_contains() {
        const ALL_USERS: &str = "/ALLUSERS";

        let all_users_switch = ALL_USERS.parse::<LogSwitch>().unwrap();

        assert!(all_users_switch.contains(ALL_USERS));
        assert!(all_users_switch.contains(ALL_USERS.to_ascii_lowercase()))
    }

    #[test]
    fn append_custom_switch() {
        const ALL_USERS: &str = "/ALLUSERS";
        const NO_RESTART: &str = "/NoRestart";

        let mut custom_switch = ALL_USERS.parse::<LogSwitch>().unwrap();

        custom_switch.push(NO_RESTART);

        assert!(custom_switch.contains(NO_RESTART));

        assert_eq!(
            custom_switch.to_string(),
            format!("{ALL_USERS} {NO_RESTART}")
        );
    }

    #[test]
    fn append_delimited_switches() {
        let mut custom_switch = " , ".parse::<LogSwitch>().unwrap();

        custom_switch.push(", /a,/b  ");
        custom_switch.push("");

        assert_eq!(custom_switch.as_str(), "/a /b");
        assert_eq!(custom_switch.iter().collect::<Vec<_>>(), ["/a", "/b"]);
    }

    #[test]
    fn switch_is_the_size_of_a_compact_string() {
        use core::mem::size_of;

        assert_eq!(size_of::<LogSwitch>(), size_of::<CompactString>());
        assert_eq!(size_of::<Option<LogSwitch>>(), size_of::<CompactString>());
        assert_eq!(
            size_of::<Option<CustomSwitch>>(),
            size_of::<CompactString>()
        );
        assert_eq!(size_of::<Switches>(), 8 * size_of::<CompactString>());
    }
}

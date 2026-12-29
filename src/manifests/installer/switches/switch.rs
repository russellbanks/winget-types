use core::{fmt, iter::FusedIterator, str::FromStr};

use compact_str::CompactString;
use thiserror::Error;

/// The arguments passed to an installer for one kind of switch, of at most `N` characters.
///
/// The text is kept exactly as it's written, since the installer decides what it means. A comma is
/// part of an argument, as in `/TASKS="desktopicon,addtopath"`. The arguments are only split, on
/// whitespace, when they're iterated over.
///
/// # Examples
///
/// ```
/// use winget_types::installer::switches::SilentSwitch;
///
/// let switch = "/S /TASKS=desktopicon,addtopath".parse::<SilentSwitch>().unwrap();
///
/// assert_eq!(switch.as_str(), "/S /TASKS=desktopicon,addtopath");
/// assert_eq!(
///     switch.iter().collect::<Vec<_>>(),
///     ["/S", "/TASKS=desktopicon,addtopath"]
/// );
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(transparent)]
pub struct InstallerSwitch<const N: usize>(CompactString);

/// The error returned when a value isn't a valid [`InstallerSwitch`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[non_exhaustive]
pub enum SwitchError<const N: usize> {
    #[error("switch must not be empty")]
    Empty,
    #[error("switch must not have more than {N} characters")]
    TooLong,
}

impl<const N: usize> InstallerSwitch<N> {
    /// The maximum number of characters in the switch.
    pub const MAX_CHAR_LENGTH: usize = N;

    /// Appends `other` to the end of this switch, after a space.
    ///
    /// `other` is kept as it's written, and nothing is appended if it's empty.
    ///
    /// # Errors
    ///
    /// Returns an `Err` and leaves the switch unchanged if it would have more than `N` characters,
    /// including the space.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::switches::SilentSwitch;
    ///
    /// let mut switch = "/S".parse::<SilentSwitch>().unwrap();
    /// switch.push("/NoRestart /NoCancel").unwrap();
    ///
    /// assert_eq!(switch.as_str(), "/S /NoRestart /NoCancel");
    /// ```
    pub fn push<S: AsRef<str>>(&mut self, other: S) -> Result<(), SwitchError<N>> {
        let other = other.as_ref();

        if other.is_empty() {
            return Ok(());
        }

        if self.0.chars().count() + 1 + other.chars().count() > N {
            return Err(SwitchError::TooLong);
        }

        self.0.push(' ');
        self.0.push_str(other);
        Ok(())
    }

    /// Returns `true` if any argument of this switch is `other`, ignoring ASCII case.
    pub fn contains<S: AsRef<str>>(&self, other: S) -> bool {
        self.iter()
            .any(|argument| argument.eq_ignore_ascii_case(other.as_ref()))
    }

    /// Returns `true` if this switch has no arguments, which is when it's only whitespace.
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }

    /// Extracts a string slice of the switch as it's written.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Returns an iterator over the arguments of this switch, which are separated by whitespace.
    ///
    /// Quotes aren't interpreted, so a quoted value with a space in it is split.
    #[must_use]
    #[inline]
    pub fn iter(&self) -> Iter<'_> {
        Iter(self.0.split_ascii_whitespace())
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
            Ok(Self(CompactString::from(s)))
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
pub struct Iter<'switch>(core::str::SplitAsciiWhitespace<'switch>);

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
    use rstest::rstest;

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

    #[rstest]
    #[case::inno_components(r#"/LANG=en /TASKS="desktopicon,languagepacks""#)]
    #[case::msi_features("ADDLOCAL=FeatureMain,FeatureEnvironment MSIINSTALLPERUSER=1")]
    #[case::repeated_spaces(r#"-q  -splash "Contoso  App""#)]
    #[case::only_a_comma(",")]
    #[case::only_a_space(" ")]
    fn text_is_unchanged(#[case] switch: &str) {
        assert_eq!(switch.parse::<CustomSwitch>().unwrap().as_str(), switch);
    }

    #[test]
    fn iterate_splits_on_spaces_only() {
        let switch = "/S  /TASKS=a,b ".parse::<LogSwitch>().unwrap();

        assert_eq!(switch.iter().collect::<Vec<_>>(), ["/S", "/TASKS=a,b"]);
    }

    #[test]
    fn only_spaces_is_empty() {
        let switch = "  ".parse::<LogSwitch>().unwrap();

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
        assert!(all_users_switch.contains(ALL_USERS.to_ascii_lowercase()));
    }

    #[test]
    fn append_custom_switch() {
        const ALL_USERS: &str = "/ALLUSERS";
        const NO_RESTART: &str = "/NoRestart";

        let mut custom_switch = ALL_USERS.parse::<LogSwitch>().unwrap();

        custom_switch.push(NO_RESTART).unwrap();

        assert!(custom_switch.contains(NO_RESTART));

        assert_eq!(
            custom_switch.to_string(),
            format!("{ALL_USERS} {NO_RESTART}")
        );
    }

    #[test]
    fn append_keeps_commas() {
        let mut custom_switch = "/S".parse::<LogSwitch>().unwrap();

        custom_switch.push("/TASKS=a,b /NoRestart").unwrap();
        custom_switch.push("").unwrap();

        assert_eq!(custom_switch.as_str(), "/S /TASKS=a,b /NoRestart");
    }

    #[test]
    fn append_over_max_length_is_unchanged() {
        // The space before the appended text takes the last character
        let full = "🦀".repeat(LogSwitch::MAX_CHAR_LENGTH - 1);
        let mut switch = full.parse::<LogSwitch>().unwrap();

        assert_eq!(switch.push("a"), Err(SwitchError::TooLong));
        assert_eq!(switch.as_str(), full);
    }

    #[test]
    fn append_up_to_max_length() {
        let mut switch = "🦀"
            .repeat(LogSwitch::MAX_CHAR_LENGTH - 2)
            .parse::<LogSwitch>()
            .unwrap();

        assert_eq!(switch.push("a"), Ok(()));
        assert_eq!(switch.as_str().chars().count(), LogSwitch::MAX_CHAR_LENGTH);

        // Nothing is appended, so a full switch accepts it
        assert_eq!(switch.push(""), Ok(()));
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

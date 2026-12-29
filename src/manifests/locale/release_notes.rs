use alloc::{borrow::Cow, string::String};
use core::{fmt, str::FromStr};

use thiserror::Error;

/// The release notes of a package version.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "String"))]
#[repr(transparent)]
pub struct ReleaseNotes(String);

/// The error returned when release notes are empty.
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[error("release notes must not be empty")]
#[non_exhaustive]
pub struct ReleaseNotesError;

impl ReleaseNotes {
    /// The maximum number of characters in [`ReleaseNotes`]. Longer release notes are
    /// truncated.
    pub const MAX_CHAR_LENGTH: usize = 10_000;

    /// Creates a new `ReleaseNotes` from any type that implements `AsRef<str>`.
    ///
    /// The whitespace around the release notes is trimmed. If they have more than 10,000
    /// characters, only the lines that fit in full are kept. If the first line doesn't fit, it's
    /// cut to 10,000 characters.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the release notes are empty or only whitespace.
    pub fn new<T: AsRef<str>>(release_notes: T) -> Result<Self, ReleaseNotesError> {
        let result =
            truncate_with_lines::<{ Self::MAX_CHAR_LENGTH }>(release_notes.as_ref().trim());
        if result.is_empty() {
            Err(ReleaseNotesError)
        } else {
            Ok(Self(result.into_owned()))
        }
    }

    /// Creates a new `ReleaseNotes` from any type that implements `<Into<String>>` without checking
    /// whether it is empty.
    ///
    /// # Safety
    ///
    /// The value must not be empty.
    #[must_use]
    #[inline]
    pub unsafe fn new_unchecked<T: Into<String>>(release_notes: T) -> Self {
        Self(release_notes.into())
    }

    /// Extracts a string slice containing the entire `ReleaseNotes`.
    #[must_use]
    #[inline]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl AsRef<str> for ReleaseNotes {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for ReleaseNotes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for ReleaseNotes {
    type Err = ReleaseNotesError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl TryFrom<String> for ReleaseNotes {
    type Error = ReleaseNotesError;

    #[inline]
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

/// Truncates `value` to the lines that fit in `N` characters, or to the first `N` characters if the
/// first line doesn't fit.
fn truncate_with_lines<const N: usize>(value: &str) -> Cow<'_, str> {
    if value.chars().count() <= N {
        return Cow::Borrowed(value);
    }

    let mut result = String::new();
    let mut current_size = 0;

    for (index, line) in value.lines().enumerate() {
        if index != 0 {
            current_size += "\n".len();
        }
        current_size += line.chars().count();
        if current_size > N {
            if index == 0 {
                result.extend(line.chars().take(N));
            }
            break;
        }
        if index != 0 {
            result.push('\n');
        }
        result.push_str(line);
    }

    // The cut can leave whitespace or blank lines at the end
    result.truncate(result.trim_end().len());

    Cow::Owned(result)
}

#[cfg(test)]
mod tests {
    use alloc::{format, string::String};

    use rstest::rstest;

    use super::{ReleaseNotes, ReleaseNotesError, truncate_with_lines};

    const MAX: usize = ReleaseNotes::MAX_CHAR_LENGTH;

    #[rstest]
    #[case("")]
    #[case(" \n ")]
    fn empty(#[case] release_notes: &str) {
        assert_eq!(ReleaseNotes::new(release_notes), Err(ReleaseNotesError));
    }

    #[test]
    fn first_line_over_max_is_cut() {
        let release_notes = ReleaseNotes::new("🦀".repeat(MAX + 1)).unwrap();

        assert_eq!(release_notes.as_str(), "🦀".repeat(MAX));
    }

    #[test]
    fn cut_line_has_no_trailing_whitespace() {
        let line = "a".repeat(MAX - 1);
        let release_notes = ReleaseNotes::new(format!("{line} b")).unwrap();

        assert_eq!(release_notes.as_str(), line);
    }

    #[test]
    fn lines_of_exactly_max_are_kept() {
        let line = "a".repeat(MAX);
        let release_notes = ReleaseNotes::new(format!("{line}\nb")).unwrap();
        assert_eq!(release_notes.as_str(), line);

        let lines = format!("a\n{}", "b".repeat(MAX - 2));
        let release_notes = ReleaseNotes::new(format!("{lines}\nc")).unwrap();
        assert_eq!(release_notes.as_str(), lines);
    }

    #[test]
    fn test_truncate_to_lines() {
        use core::fmt::Write;

        const CHAR_LIMIT: usize = 100;

        let mut buffer = String::new();
        let mut line_count = 0;
        while buffer.chars().count() <= CHAR_LIMIT {
            line_count += 1;
            writeln!(buffer, "Line {line_count}").unwrap();
        }
        let formatted = truncate_with_lines::<CHAR_LIMIT>(&buffer);
        let formatted_char_count = formatted.chars().count();
        assert!(formatted_char_count < buffer.chars().count());
        assert_eq!(formatted.trim().chars().count(), formatted_char_count);
    }
}

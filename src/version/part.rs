use core::{
    cmp::Ordering,
    hash::{Hash, Hasher},
};

/// One `.`-separated part of a [`Version`](super::Version), borrowed from the version's string.
///
/// This is WinGet's [`Version::Part`].
///
/// [`Version::Part`]: https://github.com/microsoft/winget-cli/blob/v1.30.320/src/AppInstallerSharedLib/Versions.cpp#L284-L344
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VersionPart<'version> {
    pub number: u64,
    pub supplement: Supplement<'version>,
}

impl VersionPart<'_> {
    pub const DEFAULT: Self = Self {
        number: 0,
        supplement: Supplement(""),
    };

    /// Returns `true` if this version part has a numeric value of `0` and no supplemental value.
    /// In other words, it represents just `.0`.
    ///
    /// `WinGet` ignores trailing `.0` parts in versions.
    #[inline]
    pub fn is_droppable(&self) -> bool {
        self.number == 0 && self.supplement.0.is_empty()
    }
}

impl<'version> From<&'version str> for VersionPart<'version> {
    /// Splits a part into its number and the text after it.
    ///
    /// WinGet reads the number with [`strtoull`], which accepts a sign and wraps a negative number
    /// around, so `-1` is [`u64::MAX`]. If there's no number, or it doesn't fit in a `u64`, the
    /// number is 0 and the whole part is the supplement.
    ///
    /// [`strtoull`]: https://github.com/microsoft/winget-cli/blob/v1.30.320/src/AppInstallerSharedLib/Versions.cpp#L284-L303
    fn from(value: &'version str) -> Self {
        let part = value.trim();
        let unsigned = part.strip_prefix(['+', '-']).unwrap_or(part);

        let supplement_start_index = unsigned
            .find(|char: char| !char.is_ascii_digit())
            .unwrap_or(unsigned.len());

        let (number_str, supplement) = unsigned.split_at(supplement_start_index);

        let Ok(number) = number_str.parse::<u64>() else {
            return Self {
                number: 0,
                supplement: Supplement(part),
            };
        };

        Self {
            number: if part.starts_with('-') {
                number.wrapping_neg()
            } else {
                number
            },
            supplement: Supplement(supplement),
        }
    }
}

impl PartialOrd for VersionPart<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for VersionPart<'_> {
    /// Compares the numbers, then the supplements. A part without a supplement is greater than one
    /// with it, so `1.0` is greater than `1.0-rc`.
    ///
    /// This is WinGet's [`Version::Part::operator<`].
    ///
    /// [`Version::Part::operator<`]: https://github.com/microsoft/winget-cli/blob/v1.30.320/src/AppInstallerSharedLib/Versions.cpp#L311-L339
    fn cmp(&self, other: &Self) -> Ordering {
        self.number
            .cmp(&other.number)
            .then_with(|| self.supplement.cmp(&other.supplement))
    }
}

/// The text after the number in a [`VersionPart`], such as `-beta` in `3-beta`, which is compared
/// ignoring case.
///
/// WinGet folds the case with ICU in [`FoldCase`]. Lowercasing is the same for ASCII, but not for
/// some other letters, such as `ß`, which ICU folds to `ss`.
///
/// [`FoldCase`]: https://github.com/microsoft/winget-cli/blob/v1.30.320/src/AppInstallerSharedLib/AppInstallerStrings.cpp#L491-L531
#[derive(Clone, Copy, Debug)]
pub struct Supplement<'version>(pub &'version str);

impl Supplement<'_> {
    fn lowercase(&self) -> impl Iterator<Item = char> {
        self.0.chars().flat_map(char::to_lowercase)
    }
}

impl PartialEq for Supplement<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.lowercase().eq(other.lowercase())
    }
}

impl Eq for Supplement<'_> {}

impl Hash for Supplement<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for char in self.lowercase() {
            char.hash(state);
        }
        // Marks the end, as hashing a `str` does, so that the next part isn't read as part of this
        state.write_u8(0xFF);
    }
}

impl PartialOrd for Supplement<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Supplement<'_> {
    /// Compares the text, where no text is the greatest.
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.0, other.0) {
            ("", "") => Ordering::Equal,
            ("", _) => Ordering::Greater,
            (_, "") => Ordering::Less,
            _ => self.lowercase().cmp(other.lowercase()),
        }
    }
}

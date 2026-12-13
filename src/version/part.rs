use core::cmp::Ordering;

/// One `.`-separated part of a [`Version`](super::Version), borrowed from the version's string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VersionPart<'version> {
    pub number: u64,
    pub supplement: &'version str,
}

impl VersionPart<'_> {
    pub const DEFAULT: Self = Self {
        number: 0,
        supplement: "",
    };

    /// Returns `true` if this version part has a numeric value of `0` and no supplemental value.
    /// In other words, it represents just `.0`.
    ///
    /// `WinGet` ignores trailing `.0` parts in versions.
    #[inline]
    pub fn is_droppable(&self) -> bool {
        self.number == 0 && self.supplement.is_empty()
    }
}

impl<'version> From<&'version str> for VersionPart<'version> {
    fn from(value: &'version str) -> Self {
        let part = value.trim();

        let supplement_start_index = part
            .find(|char: char| !char.is_ascii_digit())
            .unwrap_or(part.len());

        let (number_str, supplement) = part.split_at(supplement_start_index);

        let number = number_str.parse().unwrap_or_default();

        Self { number, supplement }
    }
}

impl PartialOrd for VersionPart<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for VersionPart<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.number
            .cmp(&other.number)
            .then_with(|| match (self.supplement, other.supplement) {
                ("", "") => Ordering::Equal,
                ("", _) => Ordering::Greater,
                (_, "") => Ordering::Less,
                (supplement, other_supplement) => supplement.cmp(other_supplement),
            })
    }
}

mod part;

use alloc::{borrow::Cow, string::String};
use core::{
    cmp::Ordering,
    convert::Infallible,
    fmt,
    hash::{Hash, Hasher},
    str::FromStr,
};

use compact_str::CompactString;
use itertools::Itertools;
use part::VersionPart;

/// A version with no restrictions on convention.
///
/// Only the version string is stored, so a `Version` takes no more room than a
/// [`CompactString`], and a version of up to 24 bytes doesn't allocate. The `.`-separated parts
/// that versions are compared by are read from the string each time they're needed.
#[derive(Clone, Debug, Default, Eq)]
#[repr(transparent)]
pub struct Version {
    /// The original version string, used for display, serialization, ordering and equality
    raw: CompactString,
}

impl Version {
    const SEPARATOR: char = '.';

    /// Creates a new `Version` from a string, trimming the whitespace around it.
    ///
    /// Any string is a valid version.
    pub fn new<T: AsRef<str>>(input: T) -> Self {
        Self {
            raw: CompactString::from(input.as_ref().trim()),
        }
    }

    /// Returns the parts that this version is compared by.
    ///
    /// Trailing parts that are `0` are included. They compare equal to a missing part, so only
    /// [`Hash`] has to skip them.
    ///
    /// WinGet splits a version in [`Version::Assign`], which removes those trailing parts.
    ///
    /// [`Version::Assign`]: https://github.com/microsoft/winget-cli/blob/v1.30.320/src/AppInstallerSharedLib/Versions.cpp#L49-L107
    fn parts(&self) -> impl Iterator<Item = VersionPart<'_>> + Clone {
        let raw = self.raw.as_str();

        // If there is a digit before the first separator, or a digit and no separators, trim off
        // all leading non-digit characters, such as the `v` in `v1.2.3`
        let version = match raw.find(|char: char| char.is_ascii_digit() || char == Self::SEPARATOR)
        {
            Some(index) if raw.as_bytes()[index].is_ascii_digit() => &raw[index..],
            _ => raw,
        };

        version.split(Self::SEPARATOR).map(VersionPart::from)
    }

    /// Pairs the parts of two versions. If one has fewer parts, the others are paired with `0`.
    fn zip_parts<'a, 'b>(
        &'a self,
        other: &'b Self,
    ) -> impl Iterator<Item = (VersionPart<'a>, VersionPart<'b>)> {
        self.parts()
            .zip_longest(other.parts())
            .map(|pair| pair.or(VersionPart::DEFAULT, VersionPart::DEFAULT))
    }

    /// Returns true if the version matches `latest` (case-insensitive).
    ///
    /// The latest version is always the greatest of any versions.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::Version;
    ///
    /// assert!(Version::new("latest").is_latest());
    /// assert!(Version::new("LATEST").is_latest());
    /// assert!(!Version::new("1.2.3").is_latest());
    ///
    /// assert!(Version::new("latest") > Version::new("999.999.999"));
    /// ```
    #[must_use]
    #[inline]
    pub fn is_latest(&self) -> bool {
        const LATEST: &str = "latest";

        self.raw.eq_ignore_ascii_case(LATEST)
    }

    /// Returns true if the version matches `unknown` (case-insensitive).
    ///
    /// An unknown version is always the minimum of any versions.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::Version;
    ///
    /// assert!(Version::new("unknown").is_unknown());
    /// assert!(Version::new("UNKNOWN").is_unknown());
    /// assert!(!Version::new("1.2.3").is_unknown());
    ///
    /// assert!(Version::new("unknown") < Version::new("0"));
    /// ```
    #[must_use]
    #[inline]
    pub fn is_unknown(&self) -> bool {
        const UNKNOWN: &str = "unknown";

        self.raw.eq_ignore_ascii_case(UNKNOWN)
    }

    /// Extracts a string slice containing the entire `Version`.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        self.raw.as_str()
    }

    /// Finds the closest version to this version from a given list of versions.
    ///
    /// No other version in the list is between this version and the closest one. If there are
    /// versions on both sides, the closest is the one with the smaller difference, where a part
    /// counts for more than all the parts after it. Out of `1.9.9` and `3.0.0`, the closest to
    /// `2.0.0` is `1.9.9`, but out of `1.0.0` and `2.0.0`, the closest to `1.9.9` is `1.0.0`. If
    /// both are equally close, the higher version is returned.
    ///
    /// The text after a number has an order but no size, so `1.0-alpha` and `1.0-rc` are equally
    /// close to `1.0-beta`.
    ///
    /// As `latest` is greater than every other version and `unknown` is less, the closest to
    /// `latest` is the greatest version and the closest to `unknown` is the least. Neither is the
    /// closest to any other version, unless there's nothing else in the list.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::Version;
    ///
    /// let versions = [Version::new("1.2.5"), Version::new("1.2.0")];
    ///
    /// let version = Version::new("1.2.3");
    ///
    /// assert_eq!(version.closest(&versions).map(Version::as_str), Some("1.2.5"));
    /// ```
    pub fn closest<'iter, I, T>(&self, versions: I) -> Option<&'iter T>
    where
        I: IntoIterator<Item = &'iter T>,
        &'iter T: Into<&'iter Self>,
    {
        // Unless the list has this version, the closest is next to it in order, so it's either the
        // highest of the lower versions or the lowest of the higher ones
        let mut lower = None::<&T>;
        let mut higher = None::<&T>;

        for version in versions {
            match version.into().cmp(self) {
                Ordering::Equal => return Some(version),
                Ordering::Less if lower.is_none_or(|lower| version.into() > lower.into()) => {
                    lower = Some(version);
                }
                Ordering::Greater if higher.is_none_or(|higher| version.into() < higher.into()) => {
                    higher = Some(version);
                }
                _ => {}
            }
        }

        match (lower, higher) {
            (Some(lower), Some(higher)) if self.is_closer_to_lower(lower.into(), higher.into()) => {
                Some(lower)
            }
            _ => higher.or(lower),
        }
    }

    /// Returns true if this version is closer to a lower version than to a higher one.
    fn is_closer_to_lower(&self, lower: &Self, higher: &Self) -> bool {
        // `unknown` and `latest` have no parts to compare, so any other version is closer
        if lower.is_unknown() {
            return false;
        }
        if higher.is_latest() {
            return true;
        }

        self.difference(lower)
            .zip_longest(higher.difference(self))
            .map(|pair| pair.or((0, Ordering::Equal), (0, Ordering::Equal)))
            .find(|(to_lower, to_higher)| to_lower != to_higher)
            .is_some_and(|(to_lower, to_higher)| to_lower < to_higher)
    }

    /// Subtracts each part of a lower version from the same part of this one.
    ///
    /// The text after a number can't be subtracted, so it's compared instead. As that doesn't say
    /// how far apart two texts are, the first text that differs is where the difference ends.
    fn difference(&self, lower: &Self) -> impl Iterator<Item = (i128, Ordering)> {
        self.zip_parts(lower)
            .map(|(part, lower_part)| {
                (
                    i128::from(part.number) - i128::from(lower_part.number),
                    part.supplement.cmp(&lower_part.supplement),
                )
            })
            .take_while_inclusive(|(_, text)| text.is_eq())
    }
}

impl AsRef<str> for Version {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.raw.fmt(f)
    }
}

impl FromStr for Version {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::new(s))
    }
}

impl From<&str> for Version {
    #[inline]
    fn from(s: &str) -> Self {
        Self::new(s)
    }
}

impl From<String> for Version {
    #[inline]
    fn from(s: String) -> Self {
        Self::new(s)
    }
}

impl From<&String> for Version {
    #[inline]
    fn from(s: &String) -> Self {
        Self::new(s)
    }
}

impl From<Cow<'_, str>> for Version {
    #[inline]
    fn from(s: Cow<'_, str>) -> Self {
        Self::new(s)
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw || self.cmp(other).is_eq()
    }
}

impl Hash for Version {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Versions that are equal must hash the same, so `latest` and `unknown` are hashed without
        // their case, and trailing parts that are `0` are skipped
        if self.is_latest() {
            state.write_u8(1);
        } else if self.is_unknown() {
            state.write_u8(2);
        } else {
            state.write_u8(0);

            let mut droppable = 0;
            for part in self.parts() {
                if part.is_droppable() {
                    droppable += 1;
                } else {
                    for _ in 0..core::mem::take(&mut droppable) {
                        VersionPart::DEFAULT.hash(state);
                    }
                    part.hash(state);
                }
            }
        }
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    /// Compares two versions as WinGet does in [`Version::operator<`], except for two kinds of
    /// version. WinGet also has approximate versions, such as `< 1.0`, and it reads `latest.0` as
    /// `latest`.
    ///
    /// [`Version::operator<`]: https://github.com/microsoft/winget-cli/blob/v1.30.320/src/AppInstallerSharedLib/Versions.cpp#L109-L160
    fn cmp(&self, other: &Self) -> Ordering {
        if self.raw == other.raw {
            return Ordering::Equal;
        }

        match (self.is_latest(), other.is_latest()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => match (self.is_unknown(), other.is_unknown()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Less,
                (false, true) => Ordering::Greater,
                (false, false) => self
                    .zip_parts(other)
                    .map(|(part, other_part)| part.cmp(&other_part))
                    .find(|ordering| ordering.is_ne())
                    .unwrap_or(Ordering::Equal),
            },
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Version {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        crate::utils::deserialize_from_str(deserializer)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Version {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.as_str().serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;
    use core::cmp::Ordering;

    use rstest::rstest;

    use super::{
        Version,
        part::{Supplement, VersionPart},
    };

    #[rstest]
    #[case("1.0", "1.0.0")]
    #[case("1.2.00.3", "1.2.0.3")]
    #[case("1.2.003.4", "1.2.3.4")]
    #[case("01.02.03.04", "1.2.3.4")]
    #[case("1.2.03-beta", "1.2.3-beta")]
    #[case("1.0", "1.0 ")]
    #[case("1.0", "1. 0")]
    #[case("1.0", "1.0.")]
    #[case("1.0", "Version 1.0")]
    #[case("2.4.2", "v2.4.2")]
    #[case("foo1", "bar1")]
    #[case("latest", "LATEST")]
    #[case("unknown", "UNKNOWN")]
    #[case("1.0-RC1", "1.0-rc1")]
    #[case("1.0-É", "1.0-é")]
    fn version_equality(#[case] left: &str, #[case] right: &str) {
        let left = Version::new(left);
        let right = Version::new(right);
        assert_eq!(left, right);
        assert_eq!(left.cmp(&right), Ordering::Equal);
    }

    #[rstest]
    #[case("1", "2")]
    #[case("1.2-rc", "1.2")]
    #[case("1.0-rc", "1.0")]
    #[case("1.0.0-rc", "1")]
    #[case("22.0.0-rc.1", "22.0.0")]
    #[case("22.0.0-rc.1", "22.0.0.1")]
    #[case("22.0.0-rc.1", "22.0.0.1-rc")]
    #[case("22.0.0-rc.1", "22.0.0-rc.1.1")]
    #[case("22.0.0-rc.1.1", "22.0.0-rc.1.2")]
    #[case("22.0.0-rc.1.2", "22.0.0-rc.2")]
    #[case("v0.0.1", "0.0.2")]
    #[case("v0.0.1", "v0.0.2")]
    #[case("1.a2", "1.b1")]
    #[case("alpha", "beta")]
    #[case("1.0-beta", "1.0-RC1")]
    #[case("99999999999999999999", "0")]
    #[case("1.18446744073709551616", "1.18446744073709551615")]
    #[case("1.99999999999999999998", "1.99999999999999999999")]
    #[case("2.39.13.1", "2.39.13.-1")]
    #[case("99999.99999.99999", "latest")]
    #[case("unknown", "1.2.3")]
    #[case("unknown", "latest")]
    fn version_comparison_and_inequality(#[case] left: Version, #[case] right: Version) {
        assert!(left < right);
        assert!(right > left);
        assert_ne!(left, right);
    }

    #[rstest]
    #[case("1", "2")]
    #[case("1-rc", "1")]
    #[case("1-a2", "1-b1")]
    #[case("alpha", "beta")]
    fn version_part_comparison(#[case] left: Version, #[case] right: Version) {
        assert!(left < right);
        assert!(right > left);
    }

    #[test]
    fn version_hash() {
        use core::hash::BuildHasher;

        use rustc_hash::FxBuildHasher;

        // If two keys are equal, their hashes must also be equal
        // https://doc.rust-lang.org/std/hash/trait.Hash.html#hash-and-eq

        let version1 = Version::new("1.2.3");
        let version2 = Version::new("1.2.3.0");
        assert_eq!(version1, version2);

        assert_eq!(
            FxBuildHasher.hash_one(version1),
            FxBuildHasher.hash_one(version2)
        );
    }

    #[test]
    fn only_supplement() {
        const ALPHA: &str = "alpha";

        let version = Version::new(ALPHA);
        assert_eq!(
            version.parts().collect::<Vec<_>>(),
            [VersionPart {
                number: 0,
                supplement: Supplement(ALPHA)
            }]
        );
    }

    #[rstest]
    #[case("0")]
    #[case("0.0.0")]
    #[case("0.0.0.0.0.0.0.0")]
    #[case("")]
    fn only_droppable_parts(#[case] version: Version) {
        assert!(version.parts().all(|part| part.is_droppable()));
        assert_eq!(version, Version::new("0"));
    }

    #[rstest]
    #[case("1.2.3", &[(1, ""), (2, ""), (3, "")])]
    #[case("v1.2.3", &[(1, ""), (2, ""), (3, "")])]
    #[case("Version 1.0", &[(1, ""), (0, "")])]
    #[case("1.2.03-beta", &[(1, ""), (2, ""), (3, "-beta")])]
    #[case("1. 2 .3", &[(1, ""), (2, ""), (3, "")])]
    #[case("alpha.1", &[(0, "alpha"), (1, "")])]
    #[case("a1.2", &[(1, ""), (2, "")])]
    #[case("1.0.", &[(1, ""), (0, ""), (0, "")])]
    #[case("1.-beta", &[(1, ""), (0, "-beta")])]
    #[case("1.18446744073709551615", &[(1, ""), (u64::MAX, "")])]
    #[case("1.18446744073709551616-beta", &[(1, ""), (0, "18446744073709551616-beta")])]
    #[case("1.-1", &[(1, ""), (u64::MAX, "")])]
    #[case("1.+5-beta", &[(1, ""), (5, "-beta")])]
    #[case("1.-18446744073709551616", &[(1, ""), (0, "-18446744073709551616")])]
    fn version_parts(#[case] version: Version, #[case] expected: &[(u64, &str)]) {
        let expected = expected
            .iter()
            .map(|&(number, supplement)| VersionPart {
                number,
                supplement: Supplement(supplement),
            })
            .collect::<Vec<_>>();

        assert_eq!(version.parts().collect::<Vec<_>>(), expected);
    }

    #[rstest]
    #[case("latest", "LATEST")]
    #[case("unknown", "Unknown")]
    #[case("1.2.3", "v1.2.3.0.0")]
    #[case("1.0", "1")]
    #[case("0", "")]
    #[case("1.0-RC1", "1.0-rc1")]
    fn equal_versions_hash_the_same(#[case] left: Version, #[case] right: Version) {
        use core::hash::BuildHasher;

        use rustc_hash::FxBuildHasher;

        assert_eq!(left, right);
        assert_eq!(
            FxBuildHasher.hash_one(&left),
            FxBuildHasher.hash_one(&right)
        );
    }

    #[rstest]
    #[case("latest", "latest.0")]
    #[case("unknown", "unknown.0")]
    fn equality_matches_ordering(#[case] left: Version, #[case] right: Version) {
        assert_eq!(left == right, left.cmp(&right).is_eq());
    }

    #[test]
    fn version_is_the_size_of_a_compact_string() {
        use core::mem::size_of;

        use compact_str::CompactString;

        assert_eq!(size_of::<Version>(), size_of::<CompactString>());
        assert_eq!(size_of::<Option<Version>>(), size_of::<CompactString>());
    }

    #[rstest]
    #[case("v123")]
    #[case("v1.2.3")]
    #[case("1.a2")]
    #[case("alpha")]
    fn version_display_round_trip(#[case] raw_version: &str) {
        use alloc::string::ToString;

        // The string representation of the parsed version should be the same as the raw version
        assert_eq!(Version::new(raw_version).to_string(), raw_version.trim());
    }

    #[rstest]
    #[case("1.2.3", &["1.0.0", "0.9.0", "1.5.6.3", "1.3.2"], "1.3.2")]
    #[case("10.20.30", &["10.20.29", "10.20.31", "10.20.40"], "10.20.31")]
    #[case("5.5.5", &["5.5.50", "5.5.0", "5.5.10"], "5.5.10")]
    #[case("3.0.0", &["3.0.0-beta", "3.0.0-alpha.1", "3.0.0-rc.1"], "3.0.0-rc.1")]
    #[case("2.1.0-beta", &["2.1.0-alpha", "2.1.0-beta.2", "2.1.0"], "2.1.0-beta.2")]
    #[case("1.5.0", &["1.0.0", "2.0.0"], "1.0.0")]
    #[case("3.3.3", &["1.1.1", "5.5.5"], "5.5.5")]
    #[case("3.3.3", &["5.5.5", "1.1.1"], "5.5.5")]
    #[case("2.2.2", &["2.2.2", "2.2.2", "2.2.3"], "2.2.2")]
    #[case("0.0.2", &["0.0.1", "0.0.3", "0.2.0"], "0.0.3")]
    #[case("999.999.999", &["999.999.998", "1000.0.0"], "999.999.998")]
    #[case("1.0", &["1.0-beta", "1.0-RC1"], "1.0-RC1")]
    // Versions that differ at the same part, by the same amount
    #[case("1.2.3", &["1.3.9", "1.3.0"], "1.3.0")]
    #[case("1.2.3", &["1.3.0", "1.3.9"], "1.3.0")]
    #[case("2.0.0", &["1.0.1", "1.9.0"], "1.9.0")]
    #[case("1.0-alpha", &["1.0-rc", "1.0-beta"], "1.0-beta")]
    #[case("1.0-alpha", &["1.0", "1.0-beta"], "1.0-beta")]
    #[case("1.0-rc", &["1.0-alpha", "1.0-beta"], "1.0-beta")]
    // The first part that differs does so by the same amount on both sides, so later parts decide
    #[case("2.0.0", &["1.9.9", "3.0.0"], "1.9.9")]
    #[case("2", &["1.9", "3"], "1.9")]
    #[case("1.3.0", &["1.2.9", "1.4.0"], "1.2.9")]
    #[case("1.3.0", &["1.2.0", "1.4.1"], "1.2.0")]
    #[case("1.3.4", &["1.2.9", "1.4.0"], "1.2.9")]
    #[case("1.3.5", &["1.2.9", "1.4.0"], "1.4.0")]
    #[case("2.0", &["1.18446744073709551615", "3.0"], "1.18446744073709551615")]
    // Later parts don't outweigh an earlier one
    #[case("1.9.9", &["1.0.0", "2.0.0"], "1.0.0")]
    #[case("2.0", &["1.0-beta", "2.99"], "2.99")]
    #[case("1.0", &["1.0-beta", "1.0.1"], "1.0.1")]
    // A pre-release is less than its release
    #[case("2.0", &["1.0", "3.0-beta"], "3.0-beta")]
    #[case("2.0", &["1.0-beta", "3.0"], "3.0")]
    #[case("2.0-beta", &["1.0", "3.0"], "1.0")]
    #[case("1.2.0", &["1.1.0", "1.3.0-beta"], "1.3.0-beta")]
    #[case("1.5.0-beta.1", &["1.4.0", "1.6.0"], "1.4.0")]
    #[case("2-beta", &["1", "3"], "1")]
    // How far apart two texts are is unknown, so the parts after them don't matter
    #[case("1.0-beta.3", &["1.0-alpha.9", "1.0-rc.1"], "1.0-rc.1")]
    #[case("1.0-rc.1", &["1.0-alpha.9", "1.0"], "1.0")]
    // `latest` is greater than every other version
    #[case("latest", &["1.0", "9.0", "9.5", "unknown"], "9.5")]
    #[case("latest", &["9.0", "LATEST"], "LATEST")]
    #[case("1.0", &["latest", "3.0"], "3.0")]
    #[case("0", &["latest", "3.0"], "3.0")]
    // `unknown` is less than every other version
    #[case("unknown", &["latest", "9.0", "1.5", "1.0"], "1.0")]
    #[case("unknown", &["0", "UNKNOWN"], "UNKNOWN")]
    #[case("1.0", &["unknown", "3.0"], "3.0")]
    #[case("0", &["unknown", "3.0"], "3.0")]
    // They're still found if there's nothing closer
    #[case("1.0", &["unknown", "latest"], "latest")]
    #[case("1.0", &["latest", "unknown"], "latest")]
    #[case("1.0", &["unknown"], "unknown")]
    fn closest_version(#[case] version: &str, #[case] versions: &[&str], #[case] expected: &str) {
        let versions = versions.iter().map(Version::new).collect::<Vec<_>>();
        assert_eq!(
            Version::new(version).closest(&versions),
            Some(&Version::new(expected))
        );
    }

    fn versions_in_order() -> Vec<Version> {
        let versions = [
            "unknown",
            "0",
            "0.9",
            "1.0-alpha",
            "1.0-beta",
            "1.0-beta.2",
            "1.0-rc",
            "1.0-rc.9",
            "1.0",
            "1.0.1",
            "1.2.3",
            "1.3.0",
            "1.3.9",
            "1.9.0",
            "2.0-beta",
            "2.0",
            "3.0-beta",
            "3.0",
            "10",
            "latest",
        ]
        .map(Version::new);
        assert!(versions.is_sorted());

        versions.into()
    }

    /// Of any three versions in order, the one in the middle is the closest to both of the others.
    #[test]
    fn closest_version_is_nearest_in_order() {
        let versions = versions_in_order();

        for (index, middle) in versions.iter().enumerate() {
            for low in &versions[..index] {
                for high in &versions[index + 1..] {
                    assert_eq!(low.closest([middle, high]), Some(middle));
                    assert_eq!(low.closest([high, middle]), Some(middle));
                    assert_eq!(high.closest([middle, low]), Some(middle));
                    assert_eq!(high.closest([low, middle]), Some(middle));
                }
            }
        }
    }

    /// The closest version is still the closest if it's replaced by one that is nearer in order.
    #[test]
    fn closest_version_is_closest_when_nearer() {
        let versions = versions_in_order();

        for (index, version) in versions.iter().enumerate() {
            let is_low_closest = |low: usize, high: usize| {
                version.closest([&versions[low], &versions[high]]) == Some(&versions[low])
            };

            for low in 0..index {
                for high in index + 1..versions.len() {
                    if is_low_closest(low, high) {
                        assert!(
                            low + 1 == index || is_low_closest(low + 1, high),
                            "{} is closer to {version} than {} is, but {} isn't",
                            versions[low],
                            versions[high],
                            versions[low + 1],
                        );
                    } else {
                        assert!(
                            high - 1 == index || !is_low_closest(low, high - 1),
                            "{} is closer to {version} than {} is, but {} isn't",
                            versions[high],
                            versions[low],
                            versions[high - 1],
                        );
                    }
                }
            }
        }
    }
}

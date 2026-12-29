use core::{fmt, num::NonZeroU8, str::FromStr};

use thiserror::Error;

/// The date a package was released, written as `YYYY-MM-DD`.
///
/// It's a date in the proleptic Gregorian calendar with a year from 0 to 9999, as an RFC 3339
/// full date allows. A `ReleaseDate` is ordered chronologically.
///
/// With the `chrono`, `jiff` or `time` features, it converts to and from that crate's date type.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct ReleaseDate {
    // The field order makes the derived ordering chronological. The month and day are never zero,
    // which lets an `Option<ReleaseDate>` be the same size as a `ReleaseDate`.
    year: u16,
    month: NonZeroU8,
    day: NonZeroU8,
}

/// The error returned when a value isn't a valid [`ReleaseDate`].
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ReleaseDateError {
    #[error("release date must be in the format YYYY-MM-DD")]
    InvalidFormat,
    #[error("release date year must be between 0 and {}", ReleaseDate::MAX_YEAR)]
    YearOutOfRange,
    #[error("release date month must be between 1 and 12")]
    InvalidMonth,
    #[error("release date day must be between 1 and {days_in_month} for that month")]
    InvalidDay {
        /// The number of days in the month of the date.
        days_in_month: u8,
    },
}

impl ReleaseDate {
    const MAX_YEAR: u16 = 9999;
    const LEN: usize = "YYYY-MM-DD".len();

    /// Creates a new `ReleaseDate` from a `year`, `month` and `day`.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the year is over 9999, the month isn't from 1 to 12, or the day isn't
    /// in that month.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::{ReleaseDate, ReleaseDateError};
    /// assert!(ReleaseDate::new(2024, 2, 29).is_ok());
    /// assert_eq!(
    ///     ReleaseDate::new(2023, 2, 29),
    ///     Err(ReleaseDateError::InvalidDay { days_in_month: 28 })
    /// );
    /// ```
    pub const fn new(year: u16, month: u8, day: u8) -> Result<Self, ReleaseDateError> {
        if year > Self::MAX_YEAR {
            return Err(ReleaseDateError::YearOutOfRange);
        }

        let Some(month) = NonZeroU8::new(month) else {
            return Err(ReleaseDateError::InvalidMonth);
        };
        if month.get() > 12 {
            return Err(ReleaseDateError::InvalidMonth);
        }

        let days_in_month = days_in_month(year, month.get());
        let Some(day) = NonZeroU8::new(day) else {
            return Err(ReleaseDateError::InvalidDay { days_in_month });
        };
        if day.get() > days_in_month {
            return Err(ReleaseDateError::InvalidDay { days_in_month });
        }

        Ok(Self { year, month, day })
    }

    /// Returns the year, from 0 to 9999.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::ReleaseDate;
    /// let release_date = ReleaseDate::new(2024, 7, 15).unwrap();
    /// assert_eq!(release_date.year(), 2024);
    /// ```
    #[must_use]
    #[inline]
    pub const fn year(self) -> u16 {
        self.year
    }

    /// Returns the month, from 1 to 12.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::ReleaseDate;
    /// let release_date = ReleaseDate::new(2024, 7, 15).unwrap();
    /// assert_eq!(release_date.month(), 7);
    /// ```
    #[must_use]
    #[inline]
    pub const fn month(self) -> u8 {
        self.month.get()
    }

    /// Returns the day of the month, from 1 to 31.
    ///
    /// # Examples
    ///
    /// ```
    /// # use winget_types::installer::ReleaseDate;
    /// let release_date = ReleaseDate::new(2024, 7, 15).unwrap();
    /// assert_eq!(release_date.day(), 15);
    /// ```
    #[must_use]
    #[inline]
    pub const fn day(self) -> u8 {
        self.day.get()
    }
}

const fn is_leap_year(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

const fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl fmt::Display for ReleaseDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month(), self.day())
    }
}

impl FromStr for ReleaseDate {
    type Err = ReleaseDateError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let [y1, y2, y3, y4, b'-', m1, m2, b'-', d1, d2] =
            *<&[u8; Self::LEN]>::try_from(s.as_bytes())
                .map_err(|_| ReleaseDateError::InvalidFormat)?
        else {
            return Err(ReleaseDateError::InvalidFormat);
        };

        // Unlike `u16::from_str`, this rejects a sign
        let digit = |byte: u8| {
            if byte.is_ascii_digit() {
                Ok(byte - b'0')
            } else {
                Err(ReleaseDateError::InvalidFormat)
            }
        };

        let year = [y1, y2, y3, y4]
            .into_iter()
            .try_fold(0, |year, byte| Ok(year * 10 + u16::from(digit(byte)?)))?;
        let month = digit(m1)? * 10 + digit(m2)?;
        let day = digit(d1)? * 10 + digit(d2)?;

        Self::new(year, month, day)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ReleaseDate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ReleaseDate {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        crate::utils::deserialize_from_str(deserializer)
    }
}

#[cfg(feature = "chrono")]
mod chrono_impls {
    use chrono::{Datelike, NaiveDate};

    use super::{ReleaseDate, ReleaseDateError};

    impl From<ReleaseDate> for NaiveDate {
        fn from(date: ReleaseDate) -> Self {
            Self::from_ymd_opt(date.year.into(), date.month().into(), date.day().into())
                .expect("a ReleaseDate is a valid chrono date")
        }
    }

    impl TryFrom<NaiveDate> for ReleaseDate {
        type Error = ReleaseDateError;

        /// Converts a chrono date, which fails if its year is outside 0 to 9999.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "A chrono month is from 1 to 12 and a day from 1 to 31, so they fit in a `u8`"
        )]
        fn try_from(date: NaiveDate) -> Result<Self, Self::Error> {
            let year = u16::try_from(date.year()).map_err(|_| ReleaseDateError::YearOutOfRange)?;

            Self::new(year, date.month() as u8, date.day() as u8)
        }
    }
}

#[cfg(feature = "jiff")]
mod jiff_impls {
    use jiff::civil::Date;

    use super::{ReleaseDate, ReleaseDateError};

    impl From<ReleaseDate> for Date {
        #[expect(
            clippy::cast_possible_wrap,
            reason = "A year up to 9999 fits in an `i16`, and a month and day fit in an `i8`"
        )]
        fn from(date: ReleaseDate) -> Self {
            Self::new(date.year as i16, date.month() as i8, date.day() as i8)
                .expect("a ReleaseDate is a valid jiff date")
        }
    }

    impl TryFrom<Date> for ReleaseDate {
        type Error = ReleaseDateError;

        /// Converts a jiff date, which fails if its year is negative.
        #[expect(
            clippy::cast_sign_loss,
            reason = "A jiff month is from 1 to 12 and a day from 1 to 31, so they're never negative"
        )]
        fn try_from(date: Date) -> Result<Self, Self::Error> {
            let year = u16::try_from(date.year()).map_err(|_| ReleaseDateError::YearOutOfRange)?;

            Self::new(year, date.month() as u8, date.day() as u8)
        }
    }
}

#[cfg(feature = "time")]
mod time_impls {
    use time::{Date, Month};

    use super::{ReleaseDate, ReleaseDateError};

    impl From<ReleaseDate> for Date {
        fn from(date: ReleaseDate) -> Self {
            Month::try_from(date.month())
                .and_then(|month| Self::from_calendar_date(date.year.into(), month, date.day()))
                .expect("a ReleaseDate is a valid time date")
        }
    }

    impl TryFrom<Date> for ReleaseDate {
        type Error = ReleaseDateError;

        /// Converts a time date, which fails if its year is outside 0 to 9999.
        fn try_from(date: Date) -> Result<Self, Self::Error> {
            let year = u16::try_from(date.year()).map_err(|_| ReleaseDateError::YearOutOfRange)?;

            Self::new(year, date.month().into(), date.day())
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use rstest::rstest;

    use super::{ReleaseDate, ReleaseDateError};

    #[test]
    fn size() {
        assert_eq!(size_of::<ReleaseDate>(), 4);
        assert_eq!(size_of::<Option<ReleaseDate>>(), 4);
    }

    #[rstest]
    #[case("2024-07-15", 2024, 7, 15)]
    #[case("0000-01-01", 0, 1, 1)]
    #[case("9999-12-31", 9999, 12, 31)]
    #[case::leap_year("2024-02-29", 2024, 2, 29)]
    #[case::leap_century("2000-02-29", 2000, 2, 29)]
    fn parse(#[case] input: &str, #[case] year: u16, #[case] month: u8, #[case] day: u8) {
        let date = input.parse::<ReleaseDate>().unwrap();
        assert_eq!((date.year(), date.month(), date.day()), (year, month, day));
        assert_eq!(date.to_string(), input);
    }

    #[rstest]
    #[case::empty("", ReleaseDateError::InvalidFormat)]
    #[case::no_padding("2024-7-15", ReleaseDateError::InvalidFormat)]
    #[case::slashes("2024/07/15", ReleaseDateError::InvalidFormat)]
    #[case::with_time("2024-07-15T00:00:00", ReleaseDateError::InvalidFormat)]
    #[case::sign("+024-07-15", ReleaseDateError::InvalidFormat)]
    #[case::non_digit("2024-0a-15", ReleaseDateError::InvalidFormat)]
    #[case::month_zero("2024-00-15", ReleaseDateError::InvalidMonth)]
    #[case::month_thirteen("2024-13-15", ReleaseDateError::InvalidMonth)]
    #[case::day_zero("2024-07-00", ReleaseDateError::InvalidDay { days_in_month: 31 })]
    #[case::april_31("2024-04-31", ReleaseDateError::InvalidDay { days_in_month: 30 })]
    #[case::not_leap_year("2023-02-29", ReleaseDateError::InvalidDay { days_in_month: 28 })]
    #[case::not_leap_century("1900-02-29", ReleaseDateError::InvalidDay { days_in_month: 28 })]
    fn invalid(#[case] input: &str, #[case] error: ReleaseDateError) {
        assert_eq!(input.parse::<ReleaseDate>(), Err(error));
    }

    #[test]
    fn year_out_of_range() {
        assert_eq!(
            ReleaseDate::new(10000, 1, 1),
            Err(ReleaseDateError::YearOutOfRange)
        );
    }

    #[test]
    fn chronological_order() {
        let dates = ["2023-12-31", "2024-01-01", "2024-01-02", "2024-02-01"]
            .map(|date| date.parse::<ReleaseDate>().unwrap());
        assert!(dates.is_sorted());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde() {
        let date = serde_yaml::from_str::<ReleaseDate>("2024-07-15").unwrap();
        assert_eq!(date, ReleaseDate::new(2024, 7, 15).unwrap());
        assert_eq!(serde_yaml::to_string(&date).unwrap(), "2024-07-15\n");
        assert!(serde_yaml::from_str::<ReleaseDate>("2024-02-30").is_err());
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn chrono() {
        use chrono::NaiveDate;

        let date = ReleaseDate::new(2024, 2, 29).unwrap();
        let chrono_date = NaiveDate::from(date);
        assert_eq!(chrono_date, NaiveDate::from_ymd_opt(2024, 2, 29).unwrap());
        assert_eq!(ReleaseDate::try_from(chrono_date), Ok(date));
        assert_eq!(
            ReleaseDate::try_from(NaiveDate::from_ymd_opt(-1, 1, 1).unwrap()),
            Err(ReleaseDateError::YearOutOfRange)
        );
        assert_eq!(
            ReleaseDate::try_from(NaiveDate::from_ymd_opt(10000, 1, 1).unwrap()),
            Err(ReleaseDateError::YearOutOfRange)
        );
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn jiff() {
        use jiff::civil::{Date, date};

        let release_date = ReleaseDate::new(2024, 2, 29).unwrap();
        let jiff_date = Date::from(release_date);
        assert_eq!(jiff_date, date(2024, 2, 29));
        assert_eq!(ReleaseDate::try_from(jiff_date), Ok(release_date));
        assert_eq!(
            ReleaseDate::try_from(date(-1, 1, 1)),
            Err(ReleaseDateError::YearOutOfRange)
        );
    }

    #[cfg(feature = "time")]
    #[test]
    fn time() {
        use time::{Date, Month};

        let date = ReleaseDate::new(2024, 2, 29).unwrap();
        let time_date = Date::from(date);
        assert_eq!(
            time_date,
            Date::from_calendar_date(2024, Month::February, 29).unwrap()
        );
        assert_eq!(ReleaseDate::try_from(time_date), Ok(date));
        assert_eq!(
            ReleaseDate::try_from(Date::from_calendar_date(-1, Month::January, 1).unwrap()),
            Err(ReleaseDateError::YearOutOfRange)
        );
    }
}

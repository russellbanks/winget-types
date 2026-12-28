use core::{
    cmp::Ordering,
    fmt,
    num::{NonZero, NonZeroI32, NonZeroU32, ParseIntError, TryFromIntError},
    str::FromStr,
};

/// An installer return code that means the installation succeeded.
pub type InstallerSuccessCode = InstallerReturnCode;

/// An exit code that can be returned by an installer after execution.
///
/// An `InstallerReturnCode` has the possible range of
/// ([`i32::MIN`]..=-1, 1..=[`u32::MAX`]) and cannot be 0.
///
/// WinGet stores return codes as a 32-bit `DWORD`, so a negative value and its two's complement
/// unsigned value (for example, `-1` and `4294967295`) refer to the same exit code. The written
/// form is preserved so that manifests round-trip exactly, which means that equality, hashing and
/// ordering are by written value. Use [`to_bits`](Self::to_bits) to compare by the exit code
/// WinGet would see.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[repr(transparent)]
pub struct InstallerReturnCode(Repr);

/// The value of an [`InstallerReturnCode`].
///
/// This is private, as a `Negative` could otherwise hold a positive value, which wouldn't be equal
/// to the same value in a `Positive`.
///
/// ```compile_fail,E0599
/// use core::num::NonZeroI32;
/// use winget_types::installer::InstallerReturnCode;
///
/// let code = NonZeroI32::new(5).map(InstallerReturnCode::Negative);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Repr {
    /// A value greater than 0 (1..=[`u32::MAX`]).
    Positive(NonZeroU32),

    /// A value less than 0 ([`i32::MIN`]..=-1).
    Negative(NonZeroI32),
}

impl InstallerReturnCode {
    /// The smallest value that can be represented by an `InstallerReturnCode`, equal to
    /// [`i32::MIN`].
    ///
    /// # Examples
    ///
    /// ```
    /// use core::num::NonZeroI32;
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// assert_eq!(InstallerReturnCode::MIN.to_i32(), Some(i32::MIN));
    /// assert_eq!(InstallerReturnCode::MIN.to_i32(), Some(NonZeroI32::MIN.get()));
    /// ```
    pub const MIN: Self = Self::from_non_zero_i32(NonZeroI32::MIN);

    /// The largest value that can be represented by an `InstallerReturnCode`, equal to
    /// [`u32::MAX`].
    ///
    /// # Examples
    ///
    /// ```
    /// use core::num::NonZeroU32;
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// assert_eq!(InstallerReturnCode::MAX.to_u32(), Some(u32::MAX));
    /// assert_eq!(InstallerReturnCode::MAX.to_u32(), Some(NonZeroU32::MAX.get()));
    /// ```
    pub const MAX: Self = Self::from_non_zero_u32(NonZeroU32::MAX);

    const fn from_non_zero_u32(n: NonZeroU32) -> Self {
        Self(Repr::Positive(n))
    }

    /// Every signed value is converted here, so that a `Negative` never holds a positive value.
    const fn from_non_zero_i32(n: NonZeroI32) -> Self {
        if n.is_positive() {
            Self(Repr::Positive(n.unsigned_abs()))
        } else {
            Self(Repr::Negative(n))
        }
    }

    /// Creates a new `InstallerReturnCode` from any type that implements
    /// `TryInto<InstallerReturnCode>` if the given value is not zero.
    ///
    /// This is implemented for [`u8`], [`u16`], [`u32`], [`i8`], [`i16`], [`i32`] and
    /// their [`NonZero`] equivalents.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// assert!(InstallerReturnCode::new(u8::MAX).is_some());
    /// assert!(InstallerReturnCode::new(u16::MAX).is_some());
    /// assert!(InstallerReturnCode::new(u32::MAX).is_some());
    /// assert!(InstallerReturnCode::new(i8::MIN).is_some());
    /// assert!(InstallerReturnCode::new(i16::MIN).is_some());
    /// assert!(InstallerReturnCode::new(i32::MIN).is_some());
    /// ```
    pub fn new<N: TryInto<Self>>(n: N) -> Option<Self> {
        n.try_into().ok()
    }

    /// Creates an `InstallerReturnCode` if the given value is not zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// let return_code = InstallerReturnCode::from_u32(10);
    /// assert_eq!(return_code.map(InstallerReturnCode::get), Some(10));
    ///
    /// assert!(InstallerReturnCode::from_u32(0).is_none());
    /// ```
    #[must_use]
    pub const fn from_u32(n: u32) -> Option<Self> {
        match NonZeroU32::new(n) {
            Some(n) => Some(Self::from_non_zero_u32(n)),
            None => None,
        }
    }

    /// Creates an `InstallerReturnCode` if the given value is not zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// let return_code = InstallerReturnCode::from_i32(-10);
    /// assert_eq!(return_code.map(InstallerReturnCode::get), Some(-10));
    ///
    /// assert!(InstallerReturnCode::from_i32(0).is_none());
    /// ```
    #[must_use]
    pub const fn from_i32(n: i32) -> Option<Self> {
        match NonZeroI32::new(n) {
            Some(n) => Some(Self::from_non_zero_i32(n)),
            None => None,
        }
    }

    /// Creates an `InstallerReturnCode` without checking whether the value is non-zero.
    /// This results in undefined behavior if the value is zero.
    ///
    /// # Safety
    ///
    /// The value must not be zero.
    #[must_use]
    #[inline]
    pub const unsafe fn from_u32_unchecked(n: u32) -> Self {
        Self::from_non_zero_u32(unsafe { NonZeroU32::new_unchecked(n) })
    }

    /// Creates an `InstallerReturnCode` without checking whether the value is non-zero.
    /// This results in undefined behavior if the value is zero.
    ///
    /// # Safety
    ///
    /// The value must not be zero.
    #[must_use]
    #[inline]
    pub const unsafe fn from_i32_unchecked(n: i32) -> Self {
        Self::from_non_zero_i32(unsafe { NonZeroI32::new_unchecked(n) })
    }

    /// Returns the contained value as an `i64` as both a `u32` and `i32` fit into an `i64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// # fn doctest() -> Option<()> {
    /// assert_eq!(InstallerReturnCode::new(1)?.get(), 1_i64);
    /// assert_eq!(InstallerReturnCode::MAX.get(), 4_294_967_295_i64);
    /// assert_eq!(InstallerReturnCode::MIN.get(), -2_147_483_648_i64);
    /// # Some(())
    /// # }
    /// # doctest().unwrap();
    /// ```
    #[must_use]
    #[inline]
    pub const fn get(self) -> i64 {
        match self.0 {
            Repr::Positive(n) => n.get() as i64,
            Repr::Negative(n) => n.get() as i64,
        }
    }

    /// Returns the contained value as a [`u32`] if it is positive.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// # fn doctest() -> Option<()> {
    /// let return_code = InstallerReturnCode::from_u32(50)?;
    /// assert_eq!(return_code.to_u32(), Some(50));
    ///
    /// let return_code = InstallerReturnCode::from_i32(-1)?;
    /// assert!(return_code.to_u32().is_none());
    /// # Some(())
    /// # }
    /// # doctest().unwrap();
    /// ```
    #[must_use]
    pub const fn to_u32(self) -> Option<u32> {
        match self.0 {
            Repr::Positive(n) => Some(n.get()), // 1..=u32::MAX
            Repr::Negative(_) => None,          // Negative values can never convert into a u32
        }
    }

    /// Returns the contained value as an [`i32`] if it is less than or equal to [`i32::MAX`].
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// # fn doctest() -> Option<()> {
    /// let return_code = InstallerReturnCode::from_i32(-1)?;
    /// assert_eq!(return_code.to_i32(), Some(-1));
    ///
    /// let return_code = InstallerReturnCode::from_u32(100)?;
    /// assert_eq!(return_code.to_i32(), Some(100));
    ///
    /// let return_code = InstallerReturnCode::from_u32((i32::MAX as u32) + 1)?;
    /// assert!(return_code.to_i32().is_none());
    /// # Some(())
    /// # }
    /// # doctest().unwrap();
    /// ```
    #[must_use]
    pub const fn to_i32(self) -> Option<i32> {
        match self.0 {
            // 1..=i32::MAX
            Repr::Positive(n) if n.get() <= i32::MAX.unsigned_abs() => Some(n.get().cast_signed()),
            Repr::Positive(_) => None,
            // i32::MIN..=-1
            Repr::Negative(n) => Some(n.get()),
        }
    }

    /// Returns the return code as the 32-bit `DWORD` that WinGet and Windows use for exit codes.
    ///
    /// Negative values are reinterpreted as their two's complement unsigned value, so `-1` becomes
    /// [`u32::MAX`].
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// # fn doctest() -> Option<()> {
    /// assert_eq!(InstallerReturnCode::from_u32(3010)?.to_bits(), 3010);
    /// assert_eq!(InstallerReturnCode::from_i32(-1)?.to_bits(), u32::MAX);
    /// assert_eq!(InstallerReturnCode::from_i32(-2147024891)?.to_bits(), 0x8007_0005);
    /// # Some(())
    /// # }
    /// # doctest().unwrap();
    /// ```
    #[must_use]
    #[inline]
    pub const fn to_bits(self) -> u32 {
        match self.0 {
            Repr::Positive(n) => n.get(),
            Repr::Negative(n) => n.get().cast_unsigned(),
        }
    }

    /// Creates an `InstallerReturnCode` from a 32-bit `DWORD` exit code if it is not zero.
    ///
    /// This always creates the positive form, so `from_bits(code.to_bits())` gives back a negative
    /// `code` in its unsigned form.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// # fn doctest() -> Option<()> {
    /// let return_code = InstallerReturnCode::from_i32(-1)?;
    /// assert_eq!(
    ///     InstallerReturnCode::from_bits(return_code.to_bits()),
    ///     Some(InstallerReturnCode::MAX)
    /// );
    /// assert!(InstallerReturnCode::from_bits(0).is_none());
    /// # Some(())
    /// # }
    /// # doctest().unwrap();
    /// ```
    #[must_use]
    #[inline]
    pub const fn from_bits(bits: u32) -> Option<Self> {
        Self::from_u32(bits)
    }

    /// Returns `true` if the return code is positive.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// # fn doctest() -> Option<()> {
    /// let return_code = InstallerReturnCode::from_u32(100)?;
    /// assert!(return_code.is_positive());
    /// assert!(!return_code.is_negative());
    /// # Some(())
    /// # }
    /// # doctest().unwrap();
    /// ```
    #[must_use]
    #[inline]
    pub const fn is_positive(self) -> bool {
        matches!(self.0, Repr::Positive(_))
    }

    /// Returns `true` if the return code is negative.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// # fn doctest() -> Option<()> {
    /// let return_code = InstallerReturnCode::from_i32(-1)?;
    /// assert!(return_code.is_negative());
    /// assert!(!return_code.is_positive());
    /// # Some(())
    /// # }
    /// # doctest().unwrap();
    /// ```
    #[must_use]
    #[inline]
    pub const fn is_negative(self) -> bool {
        matches!(self.0, Repr::Negative(_))
    }

    /// Returns a number representing sign of `self`.
    ///
    /// - `1` if the return code is positive
    /// - `-1` if the return code is negative
    ///
    /// # Examples
    /// ```
    /// use winget_types::installer::InstallerReturnCode;
    ///
    /// # fn doctest() -> Option<()> {
    /// assert_eq!(InstallerReturnCode::from_u32(10)?.signum(), 1);
    /// assert_eq!(InstallerReturnCode::from_i32(-10)?.signum(), -1);
    /// # Some(())
    /// # }
    /// # doctest().unwrap();
    /// ```
    #[must_use]
    #[inline]
    pub const fn signum(self) -> i8 {
        match self.0 {
            Repr::Positive(_) => 1,
            Repr::Negative(_) => -1,
        }
    }
}

impl fmt::Display for InstallerReturnCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Repr::Positive(n) => n.fmt(f),
            Repr::Negative(n) => n.fmt(f),
        }
    }
}

impl FromStr for InstallerReturnCode {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        NonZeroU32::from_str(s)
            .map(Self::from_non_zero_u32)
            .or_else(|_| NonZeroI32::from_str(s).map(Self::from_non_zero_i32))
    }
}

impl PartialOrd for InstallerReturnCode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for InstallerReturnCode {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.get().cmp(&other.get())
    }
}

impl From<InstallerReturnCode> for i64 {
    #[inline]
    fn from(value: InstallerReturnCode) -> Self {
        value.get()
    }
}

impl TryFrom<i64> for InstallerReturnCode {
    type Error = TryFromIntError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value.is_negative() {
            i32::try_from(value)
                .and_then(NonZeroI32::try_from)
                .map(Self::from_non_zero_i32)
        } else {
            u32::try_from(value)
                .and_then(NonZeroU32::try_from)
                .map(Self::from_non_zero_u32)
        }
    }
}

impl TryFrom<u64> for InstallerReturnCode {
    type Error = TryFromIntError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        u32::try_from(value)
            .and_then(NonZeroU32::try_from)
            .map(Self::from_non_zero_u32)
    }
}

macro_rules! impl_return_code_from_unsigned_int {
    ($($unsigned:ty), +) => {$(
        impl TryFrom<$unsigned> for InstallerReturnCode {
            type Error = TryFromIntError;

            fn try_from(value: $unsigned) -> Result<Self, Self::Error> {
                NonZero::<$unsigned>::try_from(value).map(Self::from)
            }
        }

        impl From<NonZero<$unsigned>> for InstallerReturnCode {
            #[inline]
            fn from(value: NonZero<$unsigned>) -> Self {
                Self::from_non_zero_u32(NonZeroU32::from(value))
            }
        }
    )*};
}

impl_return_code_from_unsigned_int!(u8, u16, u32);

macro_rules! impl_return_code_from_signed_int {
    ($($signed:ty), +) => {$(
        impl TryFrom<$signed> for InstallerReturnCode {
            type Error = TryFromIntError;

            fn try_from(value: $signed) -> Result<Self, Self::Error> {
                NonZero::<$signed>::try_from(value).map(Self::from)
            }
        }

        impl From<NonZero<$signed>> for InstallerReturnCode {
            #[inline]
            fn from(value: NonZero<$signed>) -> Self {
                Self::from_non_zero_i32(NonZeroI32::from(value))
            }
        }
    )*};
}

impl_return_code_from_signed_int!(i8, i16, i32);

#[cfg(feature = "serde")]
impl serde::Serialize for InstallerReturnCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self.0 {
            Repr::Positive(n) => serializer.serialize_u32(n.get()),
            Repr::Negative(n) => serializer.serialize_i32(n.get()),
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for InstallerReturnCode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::{Error, Unexpected};

        struct InstallerReturnCodeVisitor;

        impl serde::de::Visitor<'_> for InstallerReturnCodeVisitor {
            type Value = InstallerReturnCode;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a non-zero integer between -2147483648 and 4294967295")
            }

            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
            where
                E: Error,
            {
                InstallerReturnCode::try_from(value)
                    .map_err(|_| E::invalid_value(Unexpected::Signed(value), &self))
            }

            fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
            where
                E: Error,
            {
                InstallerReturnCode::try_from(value)
                    .map_err(|_| E::invalid_value(Unexpected::Unsigned(value), &self))
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: Error,
            {
                let integer = match value
                    .strip_prefix("0x")
                    .or_else(|| value.strip_prefix("0X"))
                {
                    Some(hex) => u32::from_str_radix(hex, 16).map(i64::from),
                    None => value.parse::<i64>(),
                };

                integer
                    .ok()
                    .and_then(|integer| InstallerReturnCode::try_from(integer).ok())
                    .ok_or_else(|| E::invalid_value(Unexpected::Str(value), &self))
            }
        }

        // WinGet reads a return code as an integer even when it's quoted, so a format that can
        // tell a string from a number is asked for either
        if deserializer.is_human_readable() {
            deserializer.deserialize_any(InstallerReturnCodeVisitor)
        } else {
            deserializer.deserialize_i64(InstallerReturnCodeVisitor)
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "serde")]
    use alloc::string::ToString;
    #[cfg(feature = "serde")]
    use core::num::NonZeroU32;
    use core::num::{IntErrorKind, NonZeroI8, NonZeroI16, NonZeroI32};

    #[cfg(feature = "serde")]
    use indoc::indoc;
    use rstest::rstest;

    use super::InstallerReturnCode;

    #[test]
    fn size() {
        assert_eq!(size_of::<InstallerReturnCode>(), size_of::<u64>());

        // Null pointer optimization
        assert_eq!(
            size_of::<InstallerReturnCode>(),
            size_of::<Option<InstallerReturnCode>>()
        );
    }

    #[test]
    fn alignment() {
        assert_eq!(align_of::<InstallerReturnCode>(), align_of::<u32>());

        // Null pointer optimization
        assert_eq!(
            align_of::<InstallerReturnCode>(),
            align_of::<Option<InstallerReturnCode>>()
        );
    }

    #[rstest]
    #[case("1", Ok(InstallerReturnCode::from_u32(1).unwrap()))]
    #[case("-1", Ok(InstallerReturnCode::from_i32(-1).unwrap()))]
    #[case("0", Err(IntErrorKind::Zero))]
    #[case("4294967295", Ok(InstallerReturnCode::from_u32(u32::MAX).unwrap()))]
    #[case("4294967296", Err(IntErrorKind::PosOverflow))]
    #[case("-2147483648", Ok(InstallerReturnCode::from_i32(i32::MIN).unwrap()))]
    #[case("-2147483649", Err(IntErrorKind::NegOverflow))]
    #[case("", Err(IntErrorKind::Empty))]
    #[case("🦀", Err(IntErrorKind::InvalidDigit))]
    fn from_str(
        #[case] str: &str,
        #[case] int_error_kind: Result<InstallerReturnCode, IntErrorKind>,
    ) {
        assert_eq!(
            str.parse::<InstallerReturnCode>()
                .map_err(|err| *err.kind()),
            int_error_kind
        );
    }

    #[rstest]
    #[case(u8::MAX)]
    #[case(u16::MAX)]
    #[case(u32::MAX)]
    #[case(i8::MIN)]
    #[case(i16::MIN)]
    #[case(i32::MIN)]
    fn get<N>(#[case] n: N)
    where
        N: TryInto<InstallerReturnCode> + Into<i64> + Copy,
    {
        assert_eq!(
            InstallerReturnCode::new(n).map(InstallerReturnCode::get),
            Some(n.into())
        );
    }

    #[rstest]
    #[case(1, Some(1))]
    #[case(-1, Some(u32::MAX))]
    #[case(i64::from(i32::MIN), Some(0x8000_0000))]
    #[case(-2_147_024_891, Some(0x8007_0005))]
    #[case(i64::from(u32::MAX), Some(u32::MAX))]
    #[case(0, None)]
    #[case(-2_147_483_649, None)]
    #[case(4_294_967_296, None)]
    fn try_from_i64_to_bits(#[case] value: i64, #[case] bits: Option<u32>) {
        assert_eq!(
            InstallerReturnCode::try_from(value)
                .ok()
                .map(InstallerReturnCode::to_bits),
            bits
        );
    }

    #[rstest]
    #[case(1, true)]
    #[case(u64::from(u32::MAX), true)]
    #[case(0, false)]
    #[case(u64::from(u32::MAX) + 1, false)]
    fn try_from_u64(#[case] value: u64, #[case] ok: bool) {
        assert_eq!(InstallerReturnCode::try_from(value).is_ok(), ok);
    }

    #[rstest]
    #[case(1, Some(1))]
    #[case(-1, Some(-1))]
    #[case(i64::from(i32::MAX), Some(i32::MAX))]
    #[case(i64::from(i32::MAX) + 1, None)]
    #[case(i64::from(i32::MIN), Some(i32::MIN))]
    fn to_i32(#[case] value: i64, #[case] expected: Option<i32>) {
        assert_eq!(
            InstallerReturnCode::try_from(value).unwrap().to_i32(),
            expected
        );
    }

    #[rstest]
    #[case(InstallerReturnCode::from_i32(5))]
    #[case(InstallerReturnCode::new(5_i8))]
    #[case(InstallerReturnCode::new(5_i16))]
    #[case(InstallerReturnCode::new(5_i32))]
    #[case(InstallerReturnCode::new(5_i64))]
    #[case(NonZeroI8::new(5).map(InstallerReturnCode::from))]
    #[case(NonZeroI16::new(5).map(InstallerReturnCode::from))]
    #[case(NonZeroI32::new(5).map(InstallerReturnCode::from))]
    #[case("5".parse().ok())]
    fn positive_signed_value_equals_unsigned(#[case] return_code: Option<InstallerReturnCode>) {
        assert_eq!(return_code, InstallerReturnCode::from_u32(5));
        assert!(return_code.is_some_and(InstallerReturnCode::is_positive));
    }

    #[test]
    fn ordering() {
        use core::cmp::Ordering;

        let positive_return_code = InstallerReturnCode::from_u32(1).unwrap();
        let negative_return_code = InstallerReturnCode::from_i32(-1).unwrap();
        assert_eq!(
            positive_return_code.cmp(&negative_return_code),
            Ordering::Greater
        );
        assert_eq!(
            negative_return_code.cmp(&positive_return_code),
            Ordering::Less
        );
        assert_eq!(
            positive_return_code.cmp(&positive_return_code),
            Ordering::Equal
        );
        assert_eq!(
            negative_return_code.cmp(&negative_return_code),
            Ordering::Equal
        );
    }

    #[cfg(feature = "serde")]
    #[derive(Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Manifest {
        installer_return_code: InstallerReturnCode,
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(
        Manifest {
            installer_return_code: InstallerReturnCode::from(NonZeroU32::MIN)
        },
        indoc! {"
            InstallerReturnCode: 1
        "}
    )]
    #[case(
        Manifest {
            installer_return_code: InstallerReturnCode::from_i32(-1).unwrap()
        },
        indoc! {"
            InstallerReturnCode: -1
        "}
    )]
    #[case(
        Manifest {
            installer_return_code: InstallerReturnCode::MAX
        },
        indoc! {"
            InstallerReturnCode: 4294967295
        "}
    )]
    #[case(
        Manifest {
            installer_return_code: InstallerReturnCode::MIN
        },
        indoc! {"
            InstallerReturnCode: -2147483648
        "}
    )]
    fn serialize(#[case] manifest: Manifest, #[case] manifest_str: &str) {
        assert_eq!(
            serde_yaml::to_string(&manifest).as_deref().map_err(|_| ()),
            Ok(manifest_str)
        );
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(
        indoc! {"
            InstallerReturnCode: 1
        "},
        Ok(Manifest {
            installer_return_code: InstallerReturnCode::from(NonZeroU32::MIN)
        })
    )]
    #[case(
        indoc! {"
            InstallerReturnCode: -1
        "},
        Ok(Manifest {
            installer_return_code: InstallerReturnCode::from_i32(-1).unwrap()
        })
    )]
    #[case(
        indoc! {"
            InstallerReturnCode: 0
        "},
        Err(())
    )]
    #[case(
        indoc! {"
            InstallerReturnCode: 4294967295
        "},
        Ok(Manifest {
            installer_return_code: InstallerReturnCode::MAX
        })
    )]
    #[case(
        indoc! {"
            InstallerReturnCode: 4294967296
        "},
        Err(())
    )]
    #[case(
        indoc! {"
            InstallerReturnCode: -2147483648
        "},
        Ok(Manifest {
            installer_return_code: InstallerReturnCode::MIN
        })
    )]
    #[case(
        indoc! {"
            InstallerReturnCode: -2147483649
        "},
        Err(())
    )]
    fn deserialize(#[case] manifest_str: &str, #[case] manifest: Result<Manifest, ()>) {
        assert_eq!(
            serde_yaml::from_str::<Manifest>(manifest_str).map_err(|_| ()),
            manifest,
        );
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#""3010""#, Some(3010))]
    #[case("'1641'", Some(1641))]
    #[case(r#""-1""#, Some(-1))]
    #[case(r#""4294967295""#, Some(4_294_967_295))]
    #[case(r#""-2147483648""#, Some(-2_147_483_648))]
    #[case(r#""0x80070005""#, Some(0x8007_0005))]
    #[case(r#""0x-1""#, None)]
    #[case(r#""0""#, None)]
    #[case(r#""4294967296""#, None)]
    #[case(r#""-2147483649""#, None)]
    #[case(r#""""#, None)]
    #[case(r#""3010a""#, None)]
    fn deserialize_quoted(#[case] return_code: &str, #[case] expected: Option<i64>) {
        assert_eq!(
            serde_yaml::from_str::<Manifest>(&alloc::format!("InstallerReturnCode: {return_code}"))
                .ok()
                .map(|manifest| manifest.installer_return_code.get()),
            expected
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_hex() {
        assert_eq!(
            serde_yaml::from_str::<Manifest>("InstallerReturnCode: 0x80070005")
                .map(|manifest| manifest.installer_return_code.to_bits())
                .ok(),
            Some(0x8007_0005)
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_error_message() {
        let error = serde_yaml::from_str::<Manifest>("InstallerReturnCode: 0").unwrap_err();
        assert!(
            error
                .to_string()
                .contains("a non-zero integer between -2147483648 and 4294967295"),
            "{error}"
        );
    }
}

use alloc::collections::BTreeSet;

use thiserror::Error;

use super::{ExpectedReturnCode, InstallerReturnCode, InstallerSuccessCode};
use crate::BoundedSet;

/// A return code was declared more than once.
///
/// An expected return code may not repeat another expected return code or a success code. Codes
/// are compared as WinGet compares them, by their 32-bit value, so `-1` and `4294967295` are
/// duplicates.
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[error("installer return code {code} appears more than once")]
pub struct DuplicateReturnCodeError {
    code: InstallerReturnCode,
}

impl DuplicateReturnCodeError {
    /// Returns the return code that was declared more than once, as it was written in the
    /// declaration that was rejected.
    #[must_use]
    #[inline]
    pub const fn code(&self) -> InstallerReturnCode {
        self.code
    }
}

/// The error returned when a value can't be added to a [`ReturnCodes`].
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ReturnCodesError {
    #[error(transparent)]
    Duplicate(#[from] DuplicateReturnCodeError),

    #[error(
        "installer must not have more than {} success codes",
        ReturnCodes::MAX_SUCCESS_CODES
    )]
    TooManySuccessCodes,

    #[error(
        "installer must not have more than {} expected return codes",
        ReturnCodes::MAX_EXPECTED_RETURN_CODES
    )]
    TooManyExpectedReturnCodes,
}

/// The success codes and expected return codes of an installer.
///
/// In a manifest these are the separate `InstallerSuccessCodes` and `ExpectedReturnCodes` lists.
/// They are kept together so that WinGet's rule is always upheld: every expected return code is
/// unique, and none of them is also a success code. Codes are compared by their 32-bit value
/// (see [`InstallerReturnCode::to_bits`]), so `-1` and `4294967295` are the same code.
///
/// Success codes may repeat by value, as WinGet allows, although each written value is only
/// stored once.
///
/// An installer with no return codes of its own uses the root's, and WinGet uses each list from
/// the root separately. That inheritance is not checked here: a root success code that is also
/// an installer's expected return code is not detected.
///
/// # Examples
///
/// ```
/// use winget_types::installer::{
///     ExpectedReturnCode, InstallerReturnCode, ReturnCodes, ReturnResponse,
/// };
///
/// # fn doctest() -> Option<()> {
/// let mut return_codes = ReturnCodes::new();
/// let code = InstallerReturnCode::new(1618)?;
///
/// assert!(return_codes
///     .insert_expected_return_code(ExpectedReturnCode::new(code, ReturnResponse::InstallInProgress))
///     .is_ok());
/// assert!(return_codes.insert_success_code(code).is_err());
/// # Some(())
/// # }
/// # doctest().unwrap();
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct ReturnCodes {
    // These are visible to the parent module so that `flatten` and `optimize` can move each list
    // on its own, as WinGet inherits each list on its own.
    pub(super) success: BoundedSet<InstallerSuccessCode, 16>,
    pub(super) expected: BoundedSet<ExpectedReturnCode, 128>,
}

impl ReturnCodes {
    /// The maximum number of success codes.
    pub const MAX_SUCCESS_CODES: usize = 16;

    /// The maximum number of expected return codes.
    pub const MAX_EXPECTED_RETURN_CODES: usize = 128;

    /// Creates an empty `ReturnCodes`.
    #[must_use]
    #[inline]
    pub const fn new() -> Self {
        Self {
            success: BoundedSet::new(),
            expected: BoundedSet::new(),
        }
    }

    /// Creates a `ReturnCodes` from success codes and expected return codes.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if:
    /// 1. An expected return code repeats another expected return code or a success code
    /// 2. There are more than 16 success codes or 128 expected return codes
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::{
    ///     ExpectedReturnCode, InstallerReturnCode, ReturnCodes, ReturnResponse,
    /// };
    ///
    /// # fn doctest() -> Option<()> {
    /// let return_codes = ReturnCodes::try_new(
    ///     [InstallerReturnCode::new(3010)?],
    ///     [ExpectedReturnCode::new(
    ///         InstallerReturnCode::new(1618)?,
    ///         ReturnResponse::InstallInProgress,
    ///     )],
    /// );
    /// assert!(return_codes.is_ok());
    ///
    /// let return_codes = ReturnCodes::try_new(
    ///     [InstallerReturnCode::new(-1)?],
    ///     [ExpectedReturnCode::new(
    ///         InstallerReturnCode::new(u32::MAX)?,
    ///         ReturnResponse::CancelledByUser,
    ///     )],
    /// );
    /// assert!(return_codes.is_err());
    /// # Some(())
    /// # }
    /// # doctest().unwrap();
    /// ```
    pub fn try_new<S, E>(
        success_codes: S,
        expected_return_codes: E,
    ) -> Result<Self, ReturnCodesError>
    where
        S: IntoIterator<Item = InstallerSuccessCode>,
        E: IntoIterator<Item = ExpectedReturnCode>,
    {
        let mut return_codes = Self {
            success: BoundedSet::try_from_iter(success_codes)
                .map_err(|_| ReturnCodesError::TooManySuccessCodes)?,
            expected: BoundedSet::new(),
        };

        for expected_return_code in expected_return_codes {
            return_codes.insert_expected_return_code(expected_return_code)?;
        }

        Ok(return_codes)
    }

    /// Returns the success codes.
    #[must_use]
    #[inline]
    pub const fn success_codes(&self) -> &BTreeSet<InstallerSuccessCode> {
        self.success.as_inner()
    }

    /// Returns the expected return codes.
    #[must_use]
    #[inline]
    pub const fn expected_return_codes(&self) -> &BTreeSet<ExpectedReturnCode> {
        self.expected.as_inner()
    }

    /// Returns the expected return code for `code`, compared by 32-bit value, if there is one.
    #[must_use]
    pub fn expected_return_code(&self, code: InstallerReturnCode) -> Option<&ExpectedReturnCode> {
        self.expected
            .iter()
            .find(|expected| expected.installer_return_code().to_bits() == code.to_bits())
    }

    /// Adds a success code. Returns whether it was newly added, like [`BTreeSet::insert`].
    ///
    /// # Errors
    ///
    /// Returns an `Err` if `code` is already an expected return code, or if there are already 16
    /// other success codes.
    pub fn insert_success_code(
        &mut self,
        code: InstallerSuccessCode,
    ) -> Result<bool, ReturnCodesError> {
        if self.expected_return_code(code).is_some() {
            return Err(DuplicateReturnCodeError { code }.into());
        }

        self.success
            .insert(code)
            .map_err(|_| ReturnCodesError::TooManySuccessCodes)
    }

    /// Adds an expected return code.
    ///
    /// # Errors
    ///
    /// Returns an `Err` if its code is already an expected return code or a success code, or if
    /// there are already 128 expected return codes.
    pub fn insert_expected_return_code(
        &mut self,
        expected_return_code: ExpectedReturnCode,
    ) -> Result<(), ReturnCodesError> {
        let code = expected_return_code.installer_return_code();
        let bits = code.to_bits();

        if self.expected_return_code(code).is_some()
            || self.success.iter().any(|success| success.to_bits() == bits)
        {
            return Err(DuplicateReturnCodeError { code }.into());
        }

        self.expected
            .insert(expected_return_code)
            .map(drop)
            .map_err(|_| ReturnCodesError::TooManyExpectedReturnCodes)
    }

    /// Removes a success code exactly as written. Returns whether it was present.
    pub fn remove_success_code(&mut self, code: InstallerSuccessCode) -> bool {
        self.success.remove(&code)
    }

    /// Removes and returns the expected return code for `code`, compared by 32-bit value, if
    /// there is one.
    pub fn remove_expected_return_code(
        &mut self,
        code: InstallerReturnCode,
    ) -> Option<ExpectedReturnCode> {
        // Codes are unique by 32-bit value, so there's at most one to remove
        let expected = self.expected_return_code(code)?.clone();
        self.expected.remove(&expected);
        Some(expected)
    }

    /// Returns these return codes, with each list that is empty taken from `fallback`.
    ///
    /// This is how an installer's return codes combine with the return codes at the root of a
    /// manifest, as each list is inherited on its own. Where a code taken from `fallback` repeats
    /// one of these codes, it's left out, so every code stays unique.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::{
    ///     ExpectedReturnCode, InstallerReturnCode, ReturnCodes, ReturnResponse,
    /// };
    ///
    /// # fn doctest() -> Option<()> {
    /// let installer = ReturnCodes::try_new([InstallerReturnCode::new(3010)?], []).ok()?;
    /// let root = ReturnCodes::try_new(
    ///     [InstallerReturnCode::new(1641)?],
    ///     [ExpectedReturnCode::new(
    ///         InstallerReturnCode::new(1618)?,
    ///         ReturnResponse::InstallInProgress,
    ///     )],
    /// )
    /// .ok()?;
    ///
    /// let return_codes = installer.or(root);
    ///
    /// assert_eq!(return_codes.success_codes().len(), 1);
    /// assert!(return_codes.expected_return_code(InstallerReturnCode::new(1618)?).is_some());
    /// # Some(())
    /// # }
    /// # doctest().unwrap();
    /// ```
    #[must_use]
    pub fn or(mut self, fallback: Self) -> Self {
        // A code that's already present is rejected, which keeps the code from `self`. Each list is
        // only filled from empty, so it can't go over its limit.
        if self.success.is_empty() {
            for code in fallback.success {
                let _ = self.insert_success_code(code);
            }
        }

        if self.expected.is_empty() {
            for expected_return_code in fallback.expected {
                let _ = self.insert_expected_return_code(expected_return_code);
            }
        }

        self
    }

    /// Returns `true` if there are no success codes and no expected return codes.
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.success.is_empty() && self.expected.is_empty()
    }

    /// Removes all success codes and expected return codes.
    #[inline]
    pub fn clear(&mut self) {
        self.success.clear();
        self.expected.clear();
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ReturnCodes {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        #[expect(
            clippy::trivially_copy_pass_by_ref,
            reason = "serde passes a reference to the field"
        )]
        fn is_empty<T>(set: &&BTreeSet<T>) -> bool {
            set.is_empty()
        }

        #[derive(serde::Serialize)]
        #[serde(rename_all = "PascalCase")]
        struct Repr<'a> {
            #[serde(rename = "InstallerSuccessCodes", skip_serializing_if = "is_empty")]
            success: &'a BTreeSet<InstallerSuccessCode>,

            #[serde(skip_serializing_if = "is_empty")]
            expected_return_codes: &'a BTreeSet<ExpectedReturnCode>,
        }

        Repr {
            success: self.success_codes(),
            expected_return_codes: self.expected_return_codes(),
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ReturnCodes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use alloc::vec::Vec;

        use serde::de::Error;

        // Expected return codes are read as a sequence so that two identical entries are
        // reported rather than merged by the set.
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "PascalCase")]
        struct Repr {
            #[serde(
                rename = "InstallerSuccessCodes",
                default,
                deserialize_with = "crate::utils::deserialize_null_as_default"
            )]
            success: BTreeSet<InstallerSuccessCode>,

            #[serde(
                default,
                deserialize_with = "crate::utils::deserialize_null_as_default"
            )]
            expected_return_codes: Vec<ExpectedReturnCode>,
        }

        let repr = Repr::deserialize(deserializer)?;
        Self::try_new(repr.success, repr.expected_return_codes).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "serde")]
    use alloc::string::ToString;

    #[cfg(feature = "serde")]
    use indoc::indoc;
    #[cfg(feature = "serde")]
    use rstest::rstest;

    use super::{DuplicateReturnCodeError, ReturnCodes, ReturnCodesError};
    use crate::installer::{ExpectedReturnCode, InstallerReturnCode, ReturnResponse};

    fn code(n: i64) -> InstallerReturnCode {
        InstallerReturnCode::try_from(n).unwrap()
    }

    fn expected(n: i64) -> ExpectedReturnCode {
        ExpectedReturnCode::new(code(n), ReturnResponse::InstallInProgress)
    }

    fn duplicate(code: InstallerReturnCode) -> ReturnCodesError {
        DuplicateReturnCodeError { code }.into()
    }

    #[test]
    fn success_codes_are_limited() {
        let mut return_codes = ReturnCodes::try_new((1..=16).map(code), []).unwrap();

        assert_eq!(return_codes.insert_success_code(code(16)), Ok(false));
        assert_eq!(
            return_codes.insert_success_code(code(17)),
            Err(ReturnCodesError::TooManySuccessCodes)
        );
        assert_eq!(
            ReturnCodes::try_new((1..=17).map(code), []),
            Err(ReturnCodesError::TooManySuccessCodes)
        );
    }

    #[test]
    fn expected_return_codes_are_limited() {
        let mut return_codes = ReturnCodes::try_new([], (1..=128).map(expected)).unwrap();

        assert_eq!(
            return_codes.insert_expected_return_code(expected(129)),
            Err(ReturnCodesError::TooManyExpectedReturnCodes)
        );
        // A repeated code is reported as that, even when the list is full
        assert_eq!(
            return_codes.insert_expected_return_code(expected(1)),
            Err(duplicate(code(1)))
        );
    }

    #[test]
    fn or_takes_each_empty_list_from_fallback() {
        let own = ReturnCodes::try_new([code(3010)], []).unwrap();
        let fallback = ReturnCodes::try_new([code(1641)], [expected(1618)]).unwrap();

        let return_codes = own.or(fallback);

        assert_eq!(
            return_codes
                .success_codes()
                .iter()
                .copied()
                .collect::<alloc::vec::Vec<_>>(),
            [code(3010)]
        );
        assert!(return_codes.expected_return_code(code(1618)).is_some());
    }

    #[test]
    fn or_leaves_out_fallback_codes_that_repeat_own_codes() {
        let own = ReturnCodes::try_new([code(1618)], []).unwrap();
        let fallback = ReturnCodes::try_new([], [expected(1618), expected(-1)]).unwrap();

        let return_codes = own.or(fallback);

        assert_eq!(return_codes.success_codes().len(), 1);
        assert!(return_codes.expected_return_code(code(1618)).is_none());
        assert!(return_codes.expected_return_code(code(-1)).is_some());
    }

    #[test]
    fn try_new_accepts_distinct_codes() {
        let return_codes =
            ReturnCodes::try_new([code(3010)], [expected(1618), expected(-1)]).unwrap();

        assert_eq!(return_codes.success_codes().len(), 1);
        assert_eq!(return_codes.expected_return_codes().len(), 2);
    }

    #[test]
    fn try_new_rejects_success_and_expected_overlap() {
        assert_eq!(
            ReturnCodes::try_new([code(1618)], [expected(1618)]),
            Err(duplicate(code(1618)))
        );
    }

    #[test]
    fn try_new_rejects_duplicate_expected_codes() {
        let repeated = ExpectedReturnCode::new(code(1618), ReturnResponse::PackageInUse);

        assert_eq!(
            ReturnCodes::try_new([], [expected(1618), repeated]),
            Err(duplicate(code(1618)))
        );
    }

    #[test]
    fn duplicates_are_compared_by_bits() {
        assert_eq!(
            ReturnCodes::try_new([code(-1)], [expected(i64::from(u32::MAX))]),
            Err(duplicate(InstallerReturnCode::MAX))
        );
        assert!(ReturnCodes::try_new([], [expected(-1), expected(i64::from(u32::MAX))]).is_err());
    }

    #[test]
    fn success_codes_may_repeat_by_bits() {
        let mut return_codes = ReturnCodes::new();

        assert_eq!(return_codes.insert_success_code(code(-1)), Ok(true));
        assert_eq!(
            return_codes.insert_success_code(InstallerReturnCode::MAX),
            Ok(true)
        );
        assert_eq!(return_codes.insert_success_code(code(-1)), Ok(false));
    }

    #[test]
    fn insert_success_code_rejects_expected_code() {
        let mut return_codes = ReturnCodes::try_new([], [expected(1618)]).unwrap();

        assert_eq!(
            return_codes.insert_success_code(code(1618)),
            Err(duplicate(code(1618)))
        );
        assert!(return_codes.success_codes().is_empty());
    }

    #[test]
    fn remove_expected_return_code_by_bits() {
        let mut return_codes = ReturnCodes::try_new([], [expected(-1)]).unwrap();

        assert_eq!(
            return_codes.remove_expected_return_code(InstallerReturnCode::MAX),
            Some(expected(-1))
        );
        assert!(return_codes.is_empty());
        assert_eq!(return_codes.insert_success_code(code(-1)), Ok(true));
    }

    #[test]
    fn remove_expected_return_code_keeps_others() {
        let with_url = ExpectedReturnCode::new_with_response_url(
            code(1641),
            ReturnResponse::RebootInitiated,
            "https://example.com/reboot".parse().unwrap(),
        );
        let mut return_codes =
            ReturnCodes::try_new([], [expected(1618), with_url.clone(), expected(3010)]).unwrap();

        assert_eq!(return_codes.remove_expected_return_code(code(1234)), None);
        assert_eq!(
            return_codes.remove_expected_return_code(code(1641)),
            Some(with_url)
        );
        assert_eq!(return_codes.remove_expected_return_code(code(1641)), None);
        assert_eq!(
            return_codes
                .expected_return_codes()
                .iter()
                .map(ExpectedReturnCode::installer_return_code)
                .collect::<alloc::vec::Vec<_>>(),
            [code(1618), code(3010)]
        );
    }

    #[cfg(feature = "serde")]
    #[derive(Debug, serde::Serialize, serde::Deserialize)]
    struct Manifest {
        #[serde(rename = "Before")]
        before: u8,

        #[serde(flatten)]
        return_codes: ReturnCodes,

        #[serde(rename = "After")]
        after: u8,
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(indoc! {"
        Before: 1
        After: 2
    "})]
    #[case(indoc! {"
        Before: 1
        InstallerSuccessCodes:
        - -1
        - 3010
        ExpectedReturnCodes:
        - InstallerReturnCode: -2147024891
          ReturnResponse: blockedByPolicy
        - InstallerReturnCode: 1618
          ReturnResponse: installInProgress
          ReturnResponseUrl: https://example.com/
        After: 2
    "})]
    fn round_trip(#[case] yaml: &str) {
        let manifest = serde_yaml::from_str::<Manifest>(yaml).unwrap();
        assert_eq!(serde_yaml::to_string(&manifest).unwrap(), yaml);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(indoc! {"
        Before: 1
        InstallerSuccessCodes:
        - 1618
        ExpectedReturnCodes:
        - InstallerReturnCode: 1618
          ReturnResponse: installInProgress
        After: 2
    "})]
    #[case(indoc! {"
        Before: 1
        ExpectedReturnCodes:
        - InstallerReturnCode: 1618
          ReturnResponse: installInProgress
        - InstallerReturnCode: 1618
          ReturnResponse: installInProgress
        After: 2
    "})]
    #[case(indoc! {"
        Before: 1
        ExpectedReturnCodes:
        - InstallerReturnCode: -1
          ReturnResponse: cancelledByUser
        - InstallerReturnCode: 4294967295
          ReturnResponse: cancelledByUser
        After: 2
    "})]
    fn deserialize_rejects_duplicates(#[case] yaml: &str) {
        let error = serde_yaml::from_str::<Manifest>(yaml).unwrap_err();
        assert!(
            error.to_string().contains("appears more than once"),
            "{error}"
        );
    }
}

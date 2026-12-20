use core::num::ParseIntError;

/// Parses one part of a dotted version, such as a manifest version or a minimum OS version.
///
/// WinGet's schema only allows a part written without a sign or leading zeros, which
/// [`u16::from_str`] would otherwise accept. The error for a sign or a leading zero is given by
/// the caller, so each version type can report it with its own error.
pub fn parse_version_part<E: From<ParseIntError>>(
    part: &str,
    sign: E,
    leading_zero: E,
) -> Result<u16, E> {
    if part.starts_with('+') {
        Err(sign)
    } else if part.len() > 1 && part.starts_with('0') {
        Err(leading_zero)
    } else {
        Ok(part.parse()?)
    }
}

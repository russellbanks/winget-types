/// Returns whether `name` can't safely be the name of a file or folder, because Windows reserves it
/// for a device or it's a relative folder.
///
/// A device name is reserved in any case and with anything after a `.`, so `con` and `CON.1` are too.
///
/// These are the names that [WinGet rejects]. It accepts `.` and a device name with only a `.` after
/// it, because it replaces a `.` at the end of a name before using it. Windows removes that `.`
/// instead, so they're reserved here.
///
/// [WinGet rejects]: https://github.com/microsoft/winget-cli/blob/v1.30.320/src/AppInstallerSharedLib/AppInstallerStrings.cpp#L786-L801
pub fn is_reserved_name(name: &str) -> bool {
    if name == "." || name.starts_with("..") {
        return true;
    }

    let stem = name.split_once('.').map_or(name, |(stem, _)| stem);

    if ["CON", "PRN", "AUX", "NUL"]
        .iter()
        .any(|device| stem.eq_ignore_ascii_case(device))
    {
        return true;
    }

    // `COM1` to `COM9` and `LPT1` to `LPT9`, where the digit can also be a superscript 1, 2 or 3
    let mut chars = stem.chars();
    matches!(
        chars.next_back(),
        Some('1'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}')
    ) && ["COM", "LPT"]
        .iter()
        .any(|port| chars.as_str().eq_ignore_ascii_case(port))
}

#[cfg(test)]
mod tests {
    use alloc::format;

    use rstest::rstest;

    use super::is_reserved_name;

    #[rstest]
    fn device_names(
        #[values(
            "CON",
            "PRN",
            "AUX",
            "NUL",
            "COM1",
            "COM9",
            "COM\u{b9}",
            "COM\u{b2}",
            "COM\u{b3}",
            "LPT1",
            "LPT9",
            "LPT\u{b9}",
            "LPT\u{b2}",
            "LPT\u{b3}",
            "con",
            "Com1"
        )]
        name: &str,
    ) {
        for extension in ["", ".", ".1", ".1.2", ".txt"] {
            assert!(is_reserved_name(&format!("{name}{extension}")));
        }
    }

    #[rstest]
    fn relative_folders(#[values(".", "..", "...", "..1", "..1.2")] name: &str) {
        assert!(is_reserved_name(name));
    }

    #[rstest]
    fn other_names(
        #[values(
            "",
            "1.2.3",
            // zarunbal.LogExpert has this version
            ".1.21.0",
            "1..2",
            "1..",
            "1.CON",
            "Contoso.App",
            "CONTOSO",
            "CON-1",
            "CON 1",
            "COM",
            "COM0",
            "COM10",
            "LPT.1",
            "1",
            "\u{b9}"
        )]
        name: &str,
    ) {
        assert!(!is_reserved_name(name));
    }
}

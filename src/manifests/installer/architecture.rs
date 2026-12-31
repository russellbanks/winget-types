use core::{fmt, str::FromStr};

use thiserror::Error;
use url::Url;

use super::VALID_FILE_EXTENSIONS;

/// The processor architecture that an installer targets.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[non_exhaustive]
pub enum Architecture {
    X86,
    X64,
    Arm,
    Arm64,
    #[default]
    Neutral,
}

/// The error returned when a value isn't a valid [`Architecture`].
#[derive(Error, Clone, Copy, Debug, Eq, PartialEq)]
#[error("architecture must be `x86`, `x64`, `arm`, `arm64` or `neutral`")]
#[non_exhaustive]
pub struct ParseArchitectureError;

const DELIMITERS: [u8; 12] = *b",/\\._-()?&=+";

const ARCHITECTURES: [(&str, Architecture); 32] = [
    ("x86-64", Architecture::X64),
    ("x86_64", Architecture::X64),
    ("x64", Architecture::X64),
    ("64-bit", Architecture::X64),
    ("64bit", Architecture::X64),
    ("win64a", Architecture::Arm64),
    ("winarm64", Architecture::Arm64),
    ("win64", Architecture::X64),
    ("winx64", Architecture::X64),
    ("ia64", Architecture::X64),
    ("amd64", Architecture::X64),
    ("x86", Architecture::X86),
    ("x32", Architecture::X86),
    ("32-bit", Architecture::X86),
    ("32bit", Architecture::X86),
    ("winx86", Architecture::X86),
    ("ia32", Architecture::X86),
    ("i386", Architecture::X86),
    ("i486", Architecture::X86),
    ("i586", Architecture::X86),
    ("i686", Architecture::X86),
    ("386", Architecture::X86),
    ("486", Architecture::X86),
    ("586", Architecture::X86),
    ("686", Architecture::X86),
    ("arm64ec", Architecture::Arm64),
    ("arm64", Architecture::Arm64),
    ("aarch64", Architecture::Arm64),
    ("arm", Architecture::Arm),
    ("armv7", Architecture::Arm),
    ("aarch", Architecture::Arm),
    ("neutral", Architecture::Neutral),
];

impl Architecture {
    /// Finds the architecture named in an installer URL, such as `x64` in `app-x64.msi`.
    ///
    /// Names such as `amd64`, `aarch64` and `i686` are recognized as well as the names a manifest
    /// uses, ignoring case. A name must have a delimiter such as `-`, `_`, `.` or `/`, or a
    /// percent-escape such as `%20`, on each side, or come straight before the file extension. If
    /// several are found, the one furthest along the URL is used. If no explicit architecture
    /// matches, `win32` in a filename with a supported installer extension can indicate x86.
    ///
    /// Returns `None` if the URL doesn't name an architecture.
    #[must_use]
    pub fn from_url(url: &str) -> Option<Self> {
        const LEGACY_ALIAS: &str = "win32";

        let url = url.to_ascii_lowercase();
        Self::from_url_with_aliases(&url, &ARCHITECTURES).or_else(|| {
            if !url.contains(LEGACY_ALIAS) {
                return None;
            }

            let parsed_url = Url::parse(&url).ok();
            let filename = match &parsed_url {
                Some(url) if !url.cannot_be_a_base() || url.scheme().len() != 1 => {
                    url.path_segments()?.next_back()
                }
                _ => url.split(['?', '#']).next()?.rsplit(['/', '\\']).next(),
            }?;

            let (_, extension) = filename.rsplit_once('.')?;
            if !VALID_FILE_EXTENSIONS.contains(&extension) {
                return None;
            }

            Self::from_url_with_aliases(filename, &[(LEGACY_ALIAS, Self::X86)])
        })
    }

    fn from_url_with_aliases(url: &str, aliases: &[(&str, Self)]) -> Option<Self> {
        fn is_delimited_at(url_bytes: &[u8], start: usize, len: usize) -> bool {
            let is_escape =
                |high: &u8, low: &u8| high.is_ascii_hexdigit() && low.is_ascii_hexdigit();

            (match &url_bytes[..start] {
                [] => true,
                [.., b'%', high, low] if is_escape(high, low) => true,
                [.., delimiter] => DELIMITERS.contains(delimiter),
            }) && (match &url_bytes[start + len..] {
                [] => true,
                [b'%', high, low, ..] if is_escape(high, low) => true,
                [delimiter, ..] => DELIMITERS.contains(delimiter),
            })
        }

        let url_bytes = url.as_bytes();

        // Check for {delimiter}{architecture}{delimiter}
        if let Some(arch) = aliases
            .iter()
            .copied()
            // For each architecture name/type pair, try to find delimited matches in the URL
            .filter_map(|(name, arch)| {
                // Find all occurrences of this architecture name in the URL (from right to left)
                url.rmatch_indices(name)
                    // Find the first (rightmost) occurrence that is properly delimited
                    .find(|&(index, _)| is_delimited_at(url_bytes, index, name.len()))
                    // If found, return a tuple of (name, arch_type, index) for comparison
                    .map(|(index, _)| (name, arch, index))
            })
            // Select the best match based on position and specificity
            .max_by_key(|(name, _, index)| {
                (
                    *index,     // Primary: prefer matches found later in the URL
                    name.len(), // Secondary: prefer longer names (e.g., x86_64 over x86)
                )
            })
            // Extract just the architecture type from the winning match
            .map(|(_, arch, _)| arch)
        {
            return Some(arch);
        }

        // If the architecture has not been found, check for {architecture}.{extension}
        for extension in VALID_FILE_EXTENSIONS {
            for &(arch_name, arch) in aliases {
                if url
                    .rfind(extension)
                    .and_then(|index| url[..index].strip_suffix('.'))
                    .is_some_and(|name| name.ends_with(arch_name))
                {
                    return Some(arch);
                }
            }
        }

        None
    }

    /// Returns `true` if the architecture is x86.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::Architecture;
    ///
    /// assert!(Architecture::X86.is_x86());
    /// ```
    #[must_use]
    #[inline]
    pub const fn is_x86(self) -> bool {
        matches!(self, Self::X86)
    }

    /// Returns `true` if the architecture is x64.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::Architecture;
    ///
    /// assert!(Architecture::X64.is_x64());
    /// ```
    #[must_use]
    #[inline]
    pub const fn is_x64(self) -> bool {
        matches!(self, Self::X64)
    }

    /// Returns `true` if the architecture is ARM.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::Architecture;
    ///
    /// assert!(Architecture::Arm.is_arm());
    /// ```
    #[must_use]
    #[inline]
    pub const fn is_arm(self) -> bool {
        matches!(self, Self::Arm)
    }

    /// Returns `true` if the architecture is ARM64.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::Architecture;
    ///
    /// assert!(Architecture::Arm64.is_arm64());
    /// ```
    #[must_use]
    #[inline]
    pub const fn is_arm64(self) -> bool {
        matches!(self, Self::Arm64)
    }

    /// Returns `true` if the architecture is neutral.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::Architecture;
    ///
    /// assert!(Architecture::Neutral.is_neutral());
    /// ```
    #[must_use]
    #[inline]
    pub const fn is_neutral(self) -> bool {
        matches!(self, Self::Neutral)
    }

    /// Returns `true` if the architecture is a 64-bit architecture.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::Architecture;
    ///
    /// assert!(Architecture::X64.is_64_bit());
    /// assert!(Architecture::Arm64.is_64_bit());
    /// assert!(!Architecture::X86.is_64_bit());
    /// assert!(!Architecture::Arm.is_64_bit());
    /// assert!(!Architecture::Neutral.is_64_bit());
    /// ```
    #[must_use]
    #[inline]
    pub const fn is_64_bit(self) -> bool {
        matches!(self, Self::X64 | Self::Arm64)
    }

    /// Returns `true` if the architecture is a 32-bit architecture.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::installer::Architecture;
    ///
    /// assert!(Architecture::X86.is_32_bit());
    /// assert!(Architecture::Arm.is_32_bit());
    /// assert!(!Architecture::X64.is_32_bit());
    /// assert!(!Architecture::Arm64.is_32_bit());
    /// assert!(!Architecture::Neutral.is_32_bit());
    /// ```
    #[must_use]
    #[inline]
    pub const fn is_32_bit(self) -> bool {
        matches!(self, Self::X86 | Self::Arm)
    }

    /// Returns the architecture as it's written in a manifest, such as `x64`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::X86 => "x86",
            Self::X64 => "x64",
            Self::Arm => "arm",
            Self::Arm64 => "arm64",
            Self::Neutral => "neutral",
        }
    }
}

impl AsRef<str> for Architecture {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Architecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

impl FromStr for Architecture {
    type Err = ParseArchitectureError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "x86" => Ok(Self::X86),
            "x64" => Ok(Self::X64),
            "arm" => Ok(Self::Arm),
            "arm64" => Ok(Self::Arm64),
            "neutral" => Ok(Self::Neutral),
            _ => Err(ParseArchitectureError),
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;

    use rstest::rstest;

    use super::Architecture;

    #[rstest]
    fn x64_architectures_at_end(
        #[values(
            "x86-64", "x86_64", "x64", "64-bit", "64bit", "Win64", "Winx64", "ia64", "amd64"
        )]
        architecture: &str,
    ) {
        assert_eq!(
            Architecture::from_url(&format!("https://www.example.com/file{architecture}.exe")),
            Some(Architecture::X64)
        );
    }

    #[rstest]
    fn x64_architectures_delimited(
        #[values(
            "x86-64", "x86_64", "x64", "64-bit", "64bit", "Win64", "Winx64", "ia64", "amd64"
        )]
        architecture: &str,
        #[values(',', '/', '\\', '.', '_', '-', '(', ')', '+')] delimiter: char,
    ) {
        assert_eq!(
            Architecture::from_url(&format!(
                "https://www.example.com/file{delimiter}{architecture}{delimiter}app.exe"
            )),
            Some(Architecture::X64)
        );
    }

    #[rstest]
    fn x86_architectures_at_end(
        #[values(
            "x86", "x32", "32-bit", "32bit", "winx86", "ia32", "i386", "i486", "i586", "i686",
            "386", "486", "586", "686"
        )]
        architecture: &str,
    ) {
        assert_eq!(
            Architecture::from_url(&format!("https://www.example.com/file{architecture}.exe")),
            Some(Architecture::X86)
        );
    }

    #[rstest]
    fn x86_architectures_delimited(
        #[values(
            "x86", "x32", "32-bit", "32bit", "winx86", "ia32", "i386", "i486", "i586", "i686",
            "386", "486", "586", "686"
        )]
        architecture: &str,
        #[values(',', '/', '\\', '.', '_', '-', '(', ')', '+')] delimiter: char,
    ) {
        assert_eq!(
            Architecture::from_url(&format!(
                "https://www.example.com/file{delimiter}{architecture}{delimiter}app.exe"
            )),
            Some(Architecture::X86)
        );
    }

    #[rstest]
    fn arm64_architectures_at_end(
        #[values("arm64ec", "arm64", "aarch64", "win64a")] architecture: &str,
    ) {
        assert_eq!(
            Architecture::from_url(&format!("https://www.example.com/file{architecture}.exe")),
            Some(Architecture::Arm64)
        );
    }

    #[rstest]
    fn arm64_architectures_delimited(
        #[values("arm64ec", "arm64", "aarch64", "win64a")] architecture: &str,
        #[values(',', '/', '\\', '.', '_', '-', '(', ')', '+')] delimiter: char,
    ) {
        assert_eq!(
            Architecture::from_url(&format!(
                "https://www.example.com/file{delimiter}{architecture}{delimiter}app.exe"
            )),
            Some(Architecture::Arm64)
        );
    }

    #[rstest]
    fn arm_architectures_at_end(#[values("arm", "armv7", "aarch")] architecture: &str) {
        assert_eq!(
            Architecture::from_url(&format!("https://www.example.com/file{architecture}.exe")),
            Some(Architecture::Arm)
        );
    }

    #[rstest]
    fn arm_architectures_delimited(
        #[values("arm", "armv7", "aarch")] architecture: &str,
        #[values(',', '/', '\\', '.', '_', '-', '(', ')', '+')] delimiter: char,
    ) {
        assert_eq!(
            Architecture::from_url(&format!(
                "https://www.example.com/file{delimiter}{architecture}{delimiter}app.exe"
            )),
            Some(Architecture::Arm)
        );
    }

    #[rstest]
    #[case::escaped_spaces(
        "https://beeper-desktop.download.beeper.com/builds/Beeper%20x64%204.2.229.exe",
        Architecture::X64
    )]
    #[case::escaped_parentheses(
        "https://resource.ymcs.ylcloud.com/yiot-manager/api/v1/terminal/program/download/f35013ee8f2942a18d927ac8f6ea697a/1/Yealink+USB+Connect%28X86%29-1.41.12.0.msi",
        Architecture::X86
    )]
    #[case::escaped_space_after(
        "https://storage.googleapis.com/win-installers.admobilize.com/admobilize-viewer/admobilize-desktop-ui-2.1.3-win32-x64%20-%20winget.msi",
        Architecture::X64
    )]
    fn architectures_delimited_by_percent_escapes(
        #[case] url: &str,
        #[case] expected: Architecture,
    ) {
        assert_eq!(Architecture::from_url(url), Some(expected));
    }

    /// `%38` is an escaped `8`, so this is `app86`.
    #[test]
    fn digits_of_a_percent_escape_are_not_an_architecture() {
        assert_eq!(
            Architecture::from_url("https://www.example.com/app%386-setup.exe"),
            None
        );
    }

    #[test]
    fn no_architecture() {
        assert_eq!(
            Architecture::from_url("https://www.example.com/file.exe"),
            None
        );
    }

    #[rstest]
    #[case("", None)]
    #[case("exe", None)]
    #[case(".exe", None)]
    #[case("a.exe", None)]
    #[case("ax64.exe", Some(Architecture::X64))]
    #[case("a386.exe", Some(Architecture::X86))]
    fn shorter_than_an_architecture_name(
        #[case] url: &str,
        #[case] expected: Option<Architecture>,
    ) {
        assert_eq!(Architecture::from_url(url), expected);
    }

    #[rstest]
    #[case::target_triple(
        "https://www.example.com/scala-cli-x86_64-pc-win32.msi",
        Some(Architecture::X64)
    )]
    #[case::repository_slug(
        "https://github.com/xhcoding/sshpass-win32/releases/download/v1.0.7/sshpass.exe",
        None
    )]
    #[case::repository_endpoint("https://github.com/xhcoding/sshpass-win32", None)]
    #[case::directory("https://example.com/downloads/win32/setup.exe", None)]
    #[case::query("https://example.com/setup.exe?arch=win32", None)]
    #[case::fragment("https://example.com/setup.exe#arch=win32", None)]
    #[case::query_extension("https://example.com/setup-win32?file=download.exe", None)]
    #[case::fragment_extension("https://example.com/setup-win32#download.exe", None)]
    #[case::host("https://win32.example.com", None)]
    #[case::opaque_url("mailto:setup-win32.exe", None)]
    #[case::legacy_archive("https://example.com/setup-win32.zip", Some(Architecture::X86))]
    #[case::bare_legacy_archive("setup-win32.zip", Some(Architecture::X86))]
    #[case::windows_drive_path(r"C:\downloads\setup-win32.exe", Some(Architecture::X86))]
    #[case::legacy_filename_suffix("https://example.com/setupWIN32.exe", Some(Architecture::X86))]
    #[case::explicit_suffix(
        "https://example.com/setup-win32-installerAMD64.exe",
        Some(Architecture::X64)
    )]
    fn win32_filename_fallback(#[case] url: &str, #[case] expected: Option<Architecture>) {
        assert_eq!(Architecture::from_url(url), expected);
    }

    #[test]
    fn win32_and_arm64_in_url() {
        assert_eq!(
            Architecture::from_url(
                "https://github.com/vim/vim-win32-installer/releases/download/v9.1.1234/gvim_9.1.1234_arm64.exe"
            ),
            Some(Architecture::Arm64)
        );
    }

    #[rstest]
    #[case("x86", Architecture::X86)]
    #[case("amd64", Architecture::X64)]
    fn architecture_query_parameter_wins_over_version_number(
        #[case] architecture: &str,
        #[case] expected: Architecture,
    ) {
        assert_eq!(
            Architecture::from_url(&format!(
                "https://definitionupdates.microsoft.com/packages/content/msert.exe?packageType=Scanner&packageVersion=1.455.386.0&arch={architecture}"
            )),
            Some(expected)
        );
    }
}

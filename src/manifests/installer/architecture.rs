use core::{fmt, str::FromStr};

use thiserror::Error;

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

/// The characters that can be next to the name of an architecture within a part of a URL.
const DELIMITERS: [u8; 7] = *b",._-()+";

/// The characters that separate the parts of a URL, such as its directories and query values.
const PART_SEPARATORS: [char; 6] = ['/', '\\', '?', '&', '#', '='];

/// The names of architectures in URLs, in order of priority.
///
/// If one part of a URL has several names, the first one in this list is used.
const ARCHITECTURES: [(&str, Architecture); 34] = [
    ("x86-64", Architecture::X64),
    ("x86_64", Architecture::X64),
    ("x64", Architecture::X64),
    ("winx64", Architecture::X64),
    ("ia64", Architecture::X64),
    ("amd64", Architecture::X64),
    ("win64a", Architecture::Arm64),
    ("win64-arm", Architecture::Arm64),
    ("winarm64", Architecture::Arm64),
    ("arm64ec", Architecture::Arm64),
    ("arm64", Architecture::Arm64),
    ("aarch64", Architecture::Arm64),
    // Before `x86`, for `x86-64bit`, but after `arm64`, as `win64` can mean any 64-bit Windows
    ("64-bit", Architecture::X64),
    ("64bit", Architecture::X64),
    ("win64", Architecture::X64),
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
    ("neutral", Architecture::Neutral),
    // This can mean Windows rather than an architecture, as in `win32-arm64`
    ("win32", Architecture::X86),
    // After the names above, as `arm` can be what a compiler builds for rather than what it runs on
    ("arm", Architecture::Arm),
    ("armv7", Architecture::Arm),
    ("aarch", Architecture::Arm),
    // These can be part of a version number
    ("386", Architecture::X86),
    ("486", Architecture::X86),
    ("586", Architecture::X86),
    ("686", Architecture::X86),
];

impl Architecture {
    /// Finds the architecture named in an installer URL, such as `x64` in `app-x64.msi`.
    ///
    /// Names such as `amd64`, `aarch64` and `i686` are recognized as well as the names a manifest
    /// uses, ignoring case. A name must have a delimiter such as `-`, `_`, `.` or `/`, or a
    /// percent-escape such as `%20`, on each side, or come straight before the file extension.
    ///
    /// If several parts of the URL name an architecture, such as a directory and the file name, the
    /// last of them is used. If that part has several names, they have an order of priority. For
    /// example, `win32` often only means Windows, so `app-x86_64-pc-win32.msi` is x64.
    ///
    /// Returns `None` if the URL doesn't name an architecture.
    #[must_use]
    pub fn from_url(url: &str) -> Option<Self> {
        fn is_delimited_at(part: &[u8], start: usize, len: usize) -> bool {
            let is_escape =
                |high: &u8, low: &u8| high.is_ascii_hexdigit() && low.is_ascii_hexdigit();

            (match &part[..start] {
                [] => true,
                [.., b'%', high, low] if is_escape(high, low) => true,
                [.., delimiter] => DELIMITERS.contains(delimiter),
            }) && (match &part[start + len..] {
                [] => true,
                [b'%', high, low, ..] if is_escape(high, low) => true,
                [delimiter, ..] => DELIMITERS.contains(delimiter),
            })
        }

        // Ignore the casing of the URL
        let url = url.to_ascii_lowercase();

        // Check each part of the URL for {delimiter}{architecture}{delimiter}, from last to first
        if let Some(arch) = url.rsplit(PART_SEPARATORS).find_map(|part| {
            ARCHITECTURES
                .into_iter()
                .find(|(name, _)| {
                    part.match_indices(name)
                        .any(|(index, _)| is_delimited_at(part.as_bytes(), index, name.len()))
                })
                .map(|(_, arch)| arch)
        }) {
            return Some(arch);
        }

        // If the architecture has not been found, check for {architecture}.{extension}
        for extension in VALID_FILE_EXTENSIONS {
            for (arch_name, arch) in ARCHITECTURES {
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
            "x86", "x32", "32-bit", "32bit", "win32", "winx86", "ia32", "i386", "i486", "i586",
            "i686", "386", "486", "586", "686"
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
            "x86", "x32", "32-bit", "32bit", "win32", "winx86", "ia32", "i386", "i486", "i586",
            "i686", "386", "486", "586", "686"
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
    // `win32` has a delimiter on each side too, but `x64` has priority over it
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
    #[case::x86_64_and_win32(
        "https://github.com/VirtusLab/scala-cli/releases/download/v1.15.0/scala-cli-x86_64-pc-win32.msi",
        Architecture::X64
    )]
    #[case::arm64_and_win32(
        "https://download.racket-lang.org/releases/8.14/installers/racket-8.14-arm64-win32-cs.exe",
        Architecture::Arm64
    )]
    #[case::win32_and_arm64(
        "https://prod.download.desktop.kiro.dev/releases/stable/win32-arm64/signed/1.4.121/kiro-ide-1.4.121-stable-win32-arm64.exe",
        Architecture::Arm64
    )]
    #[case::win64_and_aarch64(
        "https://github.com/ghostery/user-agent-desktop/releases/download/2023-07-21/Ghostery-2023.6.en-US.win64-aarch64.installer-stub.exe",
        Architecture::Arm64
    )]
    #[case::win64_and_arm(
        "https://downloads.sourceforge.net/midi-router-client/midi-router-client-2.46.0-win64-ARM.exe",
        Architecture::Arm64
    )]
    #[case::win32_and_win64(
        "https://downloads.dell.com/FOLDER15013494M/2/Dell-Command-Update-for-Win32_WYJ59_WIN64_5.7.2_A00.EXE",
        Architecture::X64
    )]
    #[case::win64_and_x86(
        "https://github.com/FreeFem/FreeFem-sources/releases/download/v4.14/FreeFem++-4.14-win64-x86-26jan.exe",
        Architecture::X64
    )]
    #[case::win32_and_neutral(
        "https://www.example.com/App.Win32_1.0.0.0_neutral__8wekyb3d8bbwe.msix",
        Architecture::Neutral
    )]
    #[case::x86_and_64bit(
        "https://cdn.mysql.com//Downloads/MySQL-Shell/mysql-shell-8.4.0-windows-x86-64bit.msi",
        Architecture::X64
    )]
    // Compilers that run on x86 or x64 and build for ARM
    #[case::arm_and_win32(
        "https://armkeil.blob.core.windows.net/developer/Files/downloads/gnu-rm/10.3-2021.10/gcc-arm-none-eabi-10.3-2021.10-win32.exe",
        Architecture::X86
    )]
    #[case::i686_and_arm(
        "https://armkeil.blob.core.windows.net/developer/Files/downloads/gnu/13.3.rel1/binrel/arm-gnu-toolchain-13.3.rel1-mingw-w64-i686-arm-none-eabi.exe",
        Architecture::X86
    )]
    #[case::x86_64_and_arm(
        "https://gitlab.arm.com/api/v4/projects/tooling%2Fgnu-toolchains-for-arm/packages/generic/gnu-toolchain/16.2.rel1/arm-gnu-toolchain-16.2.rel1-mingw-w64-x86_64-arm-none-eabi.msi",
        Architecture::X64
    )]
    #[case::version_number_and_arm(
        "https://www.example.com/app-1.0.386-arm.exe",
        Architecture::Arm
    )]
    fn priority_in_the_same_part_of_a_url(#[case] url: &str, #[case] expected: Architecture) {
        assert_eq!(Architecture::from_url(url), Some(expected));
    }

    #[rstest]
    #[case::repository(
        "https://github.com/libvips/build-win64-mxe/releases/download/v8.18.1/vips-dev-x86-all-8.18.1.zip",
        Architecture::X86
    )]
    #[case::directory("https://www.example.com/x64/app-win32.exe", Architecture::X86)]
    #[case::file_name("https://www.example.com/app-x64.exe?arch=x86", Architecture::X86)]
    fn last_part_of_a_url_has_priority(#[case] url: &str, #[case] expected: Architecture) {
        assert_eq!(Architecture::from_url(url), Some(expected));
    }

    #[rstest]
    #[case::directory(
        "https://download-installer.cdn.mozilla.net/pub/firefox/releases/115.0/win32/en-US/Firefox%20Setup%20115.0.exe"
    )]
    #[case::directory_name(
        "https://sourceforge.net/projects/sdcc/files/sdcc-win32/4.2.0/sdcc-4.2.0-setup.exe"
    )]
    #[case::escaped_directory_name(
        "https://sourceforge.net/projects/astrogrep/files/AstroGrep%20(Win32)/AstroGrep%20v4.4.7/AstroGrep_Setup_v4.4.7.exe/download"
    )]
    #[case::before_download(
        "https://sourceforge.net/projects/foo/files/foo-1.0-win32.exe/download"
    )]
    #[case::query("https://www.example.com/setup.exe?arch=win32")]
    #[case::file_name_in_query("https://www.example.com/download.php?file=setup-win32.exe")]
    #[case::port_without_scheme("example.com:8080/setup-win32.exe")]
    #[case::windows_path(r"C:\downloads\setup-win32.exe")]
    fn win32_is_x86(#[case] url: &str) {
        assert_eq!(Architecture::from_url(url), Some(Architecture::X86));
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

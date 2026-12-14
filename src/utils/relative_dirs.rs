/// The environment variables that WinGet uses for Windows folders in install locations,
/// such as `%ProgramFiles%`.
pub struct RelativeDir;

impl RelativeDir {
    /// The 64-bit Program Files folder.
    pub const PROGRAM_FILES_64: &'static str = "%ProgramFiles%";
    /// The 32-bit Program Files folder.
    pub const PROGRAM_FILES_32: &'static str = "%ProgramFiles(x86)%";
    /// The 64-bit Common Files folder.
    pub const COMMON_FILES_64: &'static str = "%CommonProgramFiles%";
    /// The 32-bit Common Files folder.
    pub const COMMON_FILES_32: &'static str = "%CommonProgramFiles(x86)%";
    /// The current user's local application data folder.
    pub const LOCAL_APP_DATA: &'static str = "%LocalAppData%";
    /// The current user's roaming application data folder.
    pub const APP_DATA: &'static str = "%AppData%";
    /// The application data folder shared by every user.
    pub const PROGRAM_DATA: &'static str = "%ProgramData%";
    /// The Windows folder.
    pub const WINDOWS_DIR: &'static str = "%WinDir%";
    /// The Windows folder, the same folder as [`WINDOWS_DIR`](Self::WINDOWS_DIR).
    pub const SYSTEM_ROOT: &'static str = "%SystemRoot%";
    /// The drive that Windows is installed on.
    pub const SYSTEM_DRIVE: &'static str = "%SystemDrive%";
    /// The current user's temporary folder.
    pub const TEMP_FOLDER: &'static str = "%Temp%";
}

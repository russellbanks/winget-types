/// Installer manifests and the types of their fields.
pub mod installer;
/// Default locale and locale manifests and the types of their fields.
pub mod locale;
mod version;

pub use installer::InstallerManifest;
pub use locale::{DefaultLocaleManifest, LocaleManifest};
pub use version::VersionManifest;

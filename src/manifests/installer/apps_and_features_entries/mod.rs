mod apps_and_features_entry;
mod display_version;

pub use apps_and_features_entry::{
    AppsAndFeaturesEntry, AppsAndFeaturesPublisher, DisplayName, ProductCode, UpgradeCode,
};
pub use display_version::{DisplayVersion, DisplayVersionError};

use crate::BoundedVec;

/// A list of up to 128 [`AppsAndFeaturesEntry`] values, the most that an installer can have.
pub type AppsAndFeaturesEntries = BoundedVec<AppsAndFeaturesEntry, 128>;

/// Returns `true` if no entry has a value, so that the list isn't written as `- {}`.
///
/// [`AppsAndFeaturesEntry::deduplicate`] can leave an entry without values.
#[cfg(feature = "serde")]
pub(super) fn all_empty(entries: &[AppsAndFeaturesEntry]) -> bool {
    entries.iter().all(AppsAndFeaturesEntry::is_empty)
}

#[cfg(test)]
mod tests {
    use super::{AppsAndFeaturesEntries, AppsAndFeaturesEntry};

    #[test]
    fn len_counts_an_entry_without_values() {
        let entries = AppsAndFeaturesEntries::from([
            AppsAndFeaturesEntry::default(),
            AppsAndFeaturesEntry {
                publisher: Some("Contoso".parse().unwrap()),
                ..AppsAndFeaturesEntry::default()
            },
        ]);

        assert_eq!(entries.len(), 2);
        assert_eq!(entries.len(), entries.iter().count());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn entries_without_values_are_not_written() {
        use crate::installer::{Architecture, Installer, InstallerManifest};

        let empty = || AppsAndFeaturesEntries::from([AppsAndFeaturesEntry::default()]);

        let installer = Installer {
            apps_and_features_entries: empty(),
            ..Installer::new(
                Architecture::X64,
                "https://example.com/app.exe".parse().unwrap(),
                "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
                    .parse()
                    .unwrap(),
            )
        };
        let yaml = serde_yaml::to_string(&installer).unwrap();
        assert!(!yaml.contains("AppsAndFeaturesEntries"), "{yaml}");

        let manifest = InstallerManifest {
            apps_and_features_entries: empty(),
            ..InstallerManifest::new("Contoso.App".parse().unwrap(), "1.2.3".parse().unwrap())
        };
        let yaml = serde_yaml::to_string(&manifest).unwrap();
        assert!(!yaml.contains("AppsAndFeaturesEntries"), "{yaml}");
    }
}

//! Tests for the `true` or `false` fields that can be set both at the root of an installer manifest
//! and in an installer.
//!
//! WinGet starts each installer with a copy of the root values and then reads the installer's own
//! values over them. An installer with `RequireExplicitUpgrade: false` is therefore different from
//! one without `RequireExplicitUpgrade` when the root has `RequireExplicitUpgrade: true`.

#![cfg(feature = "serde")]

use serde_yaml::Value;
use winget_types::InstallerManifest;

const HASH: &str = "DC0B8107F389781CE874597D4AD6470BEDD554C7F29A484C776A391591C374BD";

const FLAGS: [&str; 6] = [
    "InstallerAbortsTerminal",
    "InstallLocationRequired",
    "RequireExplicitUpgrade",
    "DisplayInstallWarnings",
    "DownloadCommandProhibited",
    "ArchiveBinariesDependOnPath",
];

/// Returns a manifest with a flag set to `root` at its root and to `x64` and `arm64` in its two
/// installers, where `None` leaves the flag out.
fn manifest(
    flag: &str,
    root: Option<bool>,
    x64: Option<bool>,
    arm64: Option<bool>,
) -> InstallerManifest {
    let line = |indent: &str, value: Option<bool>| {
        value.map_or_else(String::new, |value| format!("{indent}{flag}: {value}\n"))
    };

    let yaml = format!(
        "PackageIdentifier: Contoso.App\n\
         PackageVersion: 1.2.3\n\
         {}\
         Installers:\n\
         - Architecture: x64\n  \
           InstallerUrl: https://example.com/x64.exe\n  \
           InstallerSha256: {HASH}\n\
         {}\
         - Architecture: arm64\n  \
           InstallerUrl: https://example.com/arm64.exe\n  \
           InstallerSha256: {HASH}\n\
         {}\
         ManifestType: installer\n\
         ManifestVersion: 1.28.0\n",
        line("", root),
        line("  ", x64),
        line("  ", arm64),
    );

    serde_yaml::from_str(&yaml).unwrap_or_else(|error| panic!("{error}\n\n{yaml}"))
}

/// Returns the flag that's written at the root of the manifest and in its x64 and arm64 installers.
fn written(manifest: &InstallerManifest, flag: &str) -> [Option<bool>; 3] {
    let yaml = serde_yaml::to_value(manifest).unwrap();
    let installer = |architecture: &str| {
        yaml["Installers"]
            .as_sequence()
            .unwrap()
            .iter()
            .find(|installer| installer["Architecture"] == architecture)
            .unwrap()
            .get(flag)
            .and_then(Value::as_bool)
    };

    [
        yaml.get(flag).and_then(Value::as_bool),
        installer("x64"),
        installer("arm64"),
    ]
}

#[test]
fn false_is_written_back() {
    for flag in FLAGS {
        assert_eq!(
            written(&manifest(flag, Some(true), Some(false), None), flag),
            [Some(true), Some(false), None],
            "{flag} in an installer"
        );
        assert_eq!(
            written(&manifest(flag, Some(false), Some(true), None), flag),
            [Some(false), Some(true), None],
            "{flag} at the root"
        );
    }
}

#[test]
fn flatten_keeps_an_installers_false() {
    for flag in FLAGS {
        let mut manifest = manifest(flag, Some(true), Some(false), None);

        manifest.flatten();

        assert_eq!(
            written(&manifest, flag),
            [None, Some(false), Some(true)],
            "{flag}"
        );
    }
}

#[test]
fn optimize_keeps_an_installers_false() {
    for flag in FLAGS {
        let mut manifest = manifest(flag, Some(true), Some(false), None);

        manifest.optimize();

        assert_eq!(
            written(&manifest, flag),
            [None, Some(false), Some(true)],
            "{flag}"
        );
    }
}

#[test]
fn optimize_moves_a_shared_false_to_the_root() {
    for flag in FLAGS {
        // The root value applies to neither installer, so it can't stay
        let mut manifest = manifest(flag, Some(true), Some(false), Some(false));

        manifest.optimize();

        assert_eq!(
            written(&manifest, flag),
            [Some(false), None, None],
            "{flag}"
        );
    }
}

#[test]
fn optimize_shares_a_false_with_an_installer_that_leaves_it_out() {
    for flag in FLAGS {
        // Without a root value, WinGet uses `false` for both installers
        let mut manifest = manifest(flag, None, Some(false), None);

        manifest.optimize();

        assert_eq!(
            written(&manifest, flag),
            [Some(false), None, None],
            "{flag}"
        );
    }
}

#[test]
fn optimize_removes_a_duplicate_that_leaves_out_a_false() {
    for flag in FLAGS {
        // The arm64 installer's `true` keeps the flag from being shared at the root
        let mut with_duplicate = manifest(flag, None, Some(false), Some(true));
        let installers = with_duplicate.installers.clone();
        let without_flag = manifest(flag, None, None, None).installers[0].clone();
        with_duplicate.installers.push(without_flag).unwrap();

        with_duplicate.optimize();

        assert_eq!(with_duplicate.installers, installers, "{flag}");
    }
}

#[test]
fn merge_with_keeps_its_own_false() {
    for flag in FLAGS {
        let mut manifest = manifest(flag, None, Some(false), Some(true));

        let [x64, arm64] = [0, 1].map(|index| manifest.installers[index].clone());
        manifest.installers[0] = x64.merge_with(arm64);

        assert_eq!(
            written(&manifest, flag),
            [None, Some(false), Some(true)],
            "{flag}"
        );
    }
}

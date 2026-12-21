//! Deserializes every manifest in [winget-pkgs], the community repository of WinGet manifests.
//!
//! The test downloads winget-pkgs, which is around 300 MB, so it's ignored by default. Run it with:
//!
//! ```sh
//! cargo test --release --all-features --test winget_pkgs -- --ignored
//! ```
//!
//! It makes a shallow, bare clone of winget-pkgs in Cargo's target directory and reads the
//! manifests from Git's objects, without checking them out as files. Later runs fetch the latest
//! commit into the same clone. To read the files of a checkout you already have instead, set
//! `WINGET_PKGS_DIR` to it, or to its `manifests` folder.
//!
//! [winget-pkgs]: https://github.com/microsoft/winget-pkgs

#![cfg(feature = "serde")]

use std::{
    env, fs,
    num::{NonZero, NonZeroU32},
    panic::{self, AssertUnwindSafe},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    thread,
};

use gix::{
    ObjectId, Repository, ThreadSafeRepository,
    progress::Discard,
    remote::{Direction, fetch::Shallow},
    traverse::tree::Recorder,
};
use winget_types::{
    DefaultLocaleManifest, InstallerManifest, LocaleManifest, ManifestType, VersionManifest,
    utils::GenericManifest,
};

const DIR_VAR: &str = "WINGET_PKGS_DIR";

const REPOSITORY: &str = "https://github.com/microsoft/winget-pkgs";

const BRANCH: &str = "refs/heads/master";

const REFSPEC: &str = "+refs/heads/master:refs/heads/master";

/// Manifests in winget-pkgs that break the schema and that WinGet only accepts by accident, as
/// paths relative to the `manifests` folder.
///
/// These are skipped rather than reported. Remove an entry once the manifest is fixed upstream.
const KNOWN_INVALID: &[(&str, &str)] = &[(
    "m/Microsoft/DotNet/Runtime/2_2/2.2.8.28209/Microsoft.DotNet.Runtime.2_2.installer.yaml",
    "the installer success code -4294967285 is below the schema's minimum of -2147483648. WinGet \
     reads it as a 32-bit integer, which wraps it around to 11",
)];

/// A manifest file, by its path relative to the `manifests` folder with `/` between its parts.
struct Entry {
    path: String,
    source: Source,
}

/// Where the content of a manifest is.
enum Source {
    /// A file in a checkout.
    File(PathBuf),
    /// A blob in the clone.
    Blob(ObjectId),
}

#[test]
#[ignore = "downloads winget-pkgs, unless WINGET_PKGS_DIR names a checkout"]
fn deserializes_every_winget_pkgs_manifest() {
    let (mut entries, repo) = match env::var_os(DIR_VAR) {
        Some(dir) => (entries_in_dir(PathBuf::from(dir)), None),
        None => {
            let repo = clone_or_fetch();
            (entries_in_repo(&repo), Some(repo.into_sync()))
        }
    };

    // An entry for a manifest that no longer exists fails the test, so the list doesn't go stale
    let missing_known_invalid = KNOWN_INVALID
        .iter()
        .map(|(known_invalid, _)| *known_invalid)
        .filter(|known_invalid| !entries.iter().any(|entry| entry.path == *known_invalid))
        .collect::<Vec<_>>();
    entries.retain(|entry| {
        !KNOWN_INVALID
            .iter()
            .any(|(known_invalid, _)| entry.path == *known_invalid)
    });
    assert!(!entries.is_empty(), "no manifests found");
    entries.sort_unstable_by(|a, b| a.path.cmp(&b.path));

    // Each thread checks a contiguous run of the sorted entries, so the failures stay sorted
    let threads = thread::available_parallelism().map_or(1, NonZero::get);
    let failures = thread::scope(|scope| {
        entries
            .chunks(entries.len().div_ceil(threads))
            .map(|chunk| {
                let repo = repo.as_ref();
                scope.spawn(move || {
                    let repo = repo.map(ThreadSafeRepository::to_thread_local);
                    chunk
                        .iter()
                        .filter_map(|entry| {
                            check(entry, repo.as_ref())
                                .err()
                                .map(|error| (&entry.path, error))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|handle| handle.join().unwrap())
            .collect::<Vec<_>>()
    });

    for (path, error) in &failures {
        eprintln!("{path}\n    {error}\n");
    }
    for known_invalid in &missing_known_invalid {
        eprintln!("{known_invalid}\n    is listed in KNOWN_INVALID, but no longer exists\n");
    }

    assert!(
        failures.is_empty() && missing_known_invalid.is_empty(),
        "{} of {} manifests failed to deserialize, and {} KNOWN_INVALID entries no longer exist",
        failures.len(),
        entries.len(),
        missing_known_invalid.len()
    );
}

/// Returns a shallow, bare clone of winget-pkgs in Cargo's target directory, cloning it on the
/// first run and fetching the latest commit into it on later runs.
///
/// If the directory isn't a clone that can be fetched into, such as one left behind by an
/// interrupted clone or emptied by a cache, it's removed and cloned again. The test fails rather
/// than check an old commit if winget-pkgs can't be fetched or cloned.
fn clone_or_fetch() -> Repository {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("winget-pkgs.git");
    let should_interrupt = AtomicBool::new(false);
    let shallow = Shallow::DepthAtRemote(NonZeroU32::MIN);

    if dir.exists() {
        match gix::open(&dir) {
            Ok(repo) => match fetch(&repo, shallow.clone(), &should_interrupt) {
                Ok(()) => return repo,
                Err(error) => eprintln!(
                    "couldn't fetch into {}, so cloning again: {error}",
                    dir.display()
                ),
            },
            Err(error) => eprintln!("couldn't open {}, so cloning again: {error}", dir.display()),
        }
        fs::remove_dir_all(&dir)
            .unwrap_or_else(|error| panic!("couldn't remove {}: {error}", dir.display()));
    }

    gix::prepare_clone_bare(REPOSITORY, &dir)
        .and_then(|clone| {
            clone
                .with_shallow(shallow)
                .fetch_only(Discard, &should_interrupt)
        })
        .unwrap_or_else(|error| {
            panic!(
                "couldn't clone {REPOSITORY}: {error}. To test a checkout you already have, set \
                 {DIR_VAR}"
            )
        })
        .0
}

/// Fetches the latest commit of winget-pkgs into `repo`.
fn fetch(repo: &Repository, shallow: Shallow, should_interrupt: &AtomicBool) -> gix::Result<()> {
    let remote = repo
        .find_remote("origin")?
        .with_refspecs([REFSPEC], Direction::Fetch)?;

    remote
        .connect(Direction::Fetch)?
        .prepare_fetch(Discard, Default::default())?
        .with_shallow(shallow)
        .receive(Discard, should_interrupt)
        .map(drop)
}

/// Lists every YAML file under `manifests` in the latest commit of `master`.
///
/// This reads the ref that the fetch updates rather than `HEAD`, which a new repository points to
/// a branch with no commits until a clone finishes.
fn entries_in_repo(repo: &Repository) -> Vec<Entry> {
    let manifests = repo
        .find_reference(BRANCH)
        .unwrap_or_else(|error| panic!("couldn't find {BRANCH}: {error}"))
        .peel_to_commit()
        .unwrap()
        .tree()
        .unwrap()
        .find_entry("manifests")
        .expect("winget-pkgs has a manifests folder")
        .object()
        .unwrap()
        .into_tree();

    let mut recorder = Recorder::default();
    manifests.traverse().breadthfirst(&mut recorder).unwrap();

    recorder
        .records
        .into_iter()
        .filter(|record| record.mode.is_blob() && record.filepath.ends_with(b".yaml"))
        .map(|record| Entry {
            path: record.filepath.to_string(),
            source: Source::Blob(record.oid),
        })
        .collect()
}

/// Lists every YAML file in `dir`, or in its `manifests` folder if it has one.
fn entries_in_dir(dir: PathBuf) -> Vec<Entry> {
    let manifests = dir.join("manifests");
    let root = if manifests.is_dir() { manifests } else { dir };

    let mut paths = Vec::new();
    collect_yaml_files(&root, &mut paths);

    paths
        .into_iter()
        .map(|path| Entry {
            path: path
                .strip_prefix(&root)
                .unwrap()
                .components()
                .map(|component| component.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/"),
            source: Source::File(path),
        })
        .collect()
}

/// Adds the path of every YAML file in `dir` and its subdirectories to `paths`.
fn collect_yaml_files(dir: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            collect_yaml_files(&path, paths);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "yaml")
        {
            paths.push(path);
        }
    }
}

/// Deserializes a manifest as the type that its `ManifestType` names.
///
/// A panic is caught and returned as an error, so that it's reported with the manifest's path.
fn check(entry: &Entry, repo: Option<&Repository>) -> Result<(), String> {
    let yaml = match &entry.source {
        Source::File(path) => fs::read_to_string(path).map_err(|error| error.to_string())?,
        Source::Blob(id) => {
            let blob = repo
                .expect("blobs are only listed from a clone")
                .find_blob(*id)
                .map_err(|error| error.to_string())?;
            String::from_utf8(blob.detach().data).map_err(|error| error.to_string())?
        }
    };

    // yaml_serde misreads a byte order mark that's directly followed by a key, rather than by a
    // comment, so remove it as WinGet does
    let yaml = yaml.strip_prefix('\u{FEFF}').unwrap_or(&yaml);

    panic::catch_unwind(AssertUnwindSafe(|| deserialize(yaml)))
        .map_err(|payload| {
            let message = payload
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
                .unwrap_or("unknown panic");
            format!("panicked: {message}")
        })?
        .map_err(|error| error.to_string())
}

fn deserialize(yaml: &str) -> Result<(), serde_yaml::Error> {
    match serde_yaml::from_str::<GenericManifest>(yaml)?.r#type {
        ManifestType::Installer => serde_yaml::from_str::<InstallerManifest>(yaml).map(drop),
        ManifestType::DefaultLocale => {
            serde_yaml::from_str::<DefaultLocaleManifest>(yaml).map(drop)
        }
        ManifestType::Locale => serde_yaml::from_str::<LocaleManifest>(yaml).map(drop),
        ManifestType::Version => serde_yaml::from_str::<VersionManifest>(yaml).map(drop),
        other => Err(serde::de::Error::custom(format_args!(
            "no manifest type to read `{other}` as"
        ))),
    }
}

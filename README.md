# WinGet Types

[![CI Status](https://github.com/russellbanks/winget-types/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/russellbanks/winget-types/actions?query=branch:main)
[![Latest version](https://img.shields.io/crates/v/winget-types.svg)](https://crates.io/crates/winget-types)
[![Documentation](https://docs.rs/winget-types/badge.svg)](https://docs.rs/winget-types)
![License](https://img.shields.io/crates/l/winget-types.svg)

Rust types for the manifests of the [Windows Package Manager](https://learn.microsoft.com/windows/package-manager/)
(WinGet), following version 1.28.0 of the manifest schema.

Each value with a rule in the schema, such as a package identifier or a publisher, has its own type
that checks the rule when it's created. A manifest that's read in is valid as soon as it's parsed.

## Usage

Add this to your `Cargo.toml`, with the `serde` feature to read and write manifests:

```toml
[dependencies]
winget-types = { version = "0.6", features = ["serde"] }
```

Then read a manifest with any serde YAML crate, such as [`yaml_serde`](https://crates.io/crates/yaml_serde):

```rust
use winget_types::installer::{Architecture, InstallerManifest};

let yaml = std::fs::read_to_string("Contoso.App.installer.yaml")?;
let manifest: InstallerManifest = yaml_serde::from_str(&yaml)?;

for installer in &manifest.installers {
    if installer.architecture == Architecture::X64 {
        println!("{}", installer.url);
    }
}
```

## Features

| Feature                    | Default | Description                                                                      |
|----------------------------|---------|----------------------------------------------------------------------------------|
| `std`                      | Yes     | Uses the standard library. Without it, the crate is `no_std` and needs `alloc`.  |
| `serde`                    | No      | Implements `Serialize` and `Deserialize` for the manifests and their values.     |
| `chrono`, `jiff` or `time` | No      | Converts a `ReleaseDate` to and from the date type of the crate with that name.  |

For `no_std`, turn off the default features:

```toml
[dependencies]
winget-types = { version = "0.6", default-features = false, features = ["serde"] }
```

## License

Licensed under either of:

* Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE.md) or https://www.apache.org/licenses/LICENSE-2.0)
* MIT license ([LICENSE-MIT](LICENSE-MIT.md) or https://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as
defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

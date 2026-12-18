#[cfg(feature = "serde")]
use core::str::FromStr;

use enumset::EnumSet;

#[cfg(feature = "serde")]
use super::CapabilityError;
use super::{Capability, RestrictedCapability};

/// The capabilities and restricted capabilities of an MSIX package.
///
/// In a manifest these are the separate `Capabilities` and `RestrictedCapabilities` lists.
///
/// Some manifests list restricted capabilities such as `runFullTrust` under `Capabilities`, which
/// the schema allows. [`restricted`](Self::restricted) includes them, but they're written back
/// where they were, since WinGet inherits them with the `Capabilities` list. Moving them could
/// change what an installer inherits from the root of its manifest. [`InstallerManifest::flatten`]
/// and [`InstallerManifest::optimize`] move them to `RestrictedCapabilities` once each installer
/// has all of its own capabilities.
///
/// # Examples
///
/// ```
/// use winget_types::installer::{Capabilities, Capability, RestrictedCapability};
///
/// let mut capabilities = Capabilities::new(
///     Capability::InternetClient | Capability::Microphone,
///     RestrictedCapability::RunFullTrust.into(),
/// );
/// capabilities.insert(Capability::Webcam);
///
/// assert!(capabilities.unrestricted().contains(Capability::Microphone));
/// assert!(capabilities.restricted().contains(RestrictedCapability::RunFullTrust));
/// ```
///
/// [`InstallerManifest::flatten`]: crate::installer::InstallerManifest::flatten
/// [`InstallerManifest::optimize`]: crate::installer::InstallerManifest::optimize
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Capabilities {
    // These are visible to the installer module so that `flatten` and `optimize` can move each
    // list on its own, as WinGet inherits each list on its own.
    /// The `Capabilities` list, apart from any restricted capabilities in it.
    pub(in crate::manifests::installer) unrestricted: EnumSet<Capability>,

    /// The restricted capabilities in the `Capabilities` list.
    pub(in crate::manifests::installer) misfiled: EnumSet<RestrictedCapability>,

    /// The `RestrictedCapabilities` list.
    pub(in crate::manifests::installer) restricted: EnumSet<RestrictedCapability>,
}

impl Capabilities {
    /// Creates `Capabilities` from capabilities and restricted capabilities.
    #[must_use]
    #[inline]
    pub const fn new(
        unrestricted: EnumSet<Capability>,
        restricted: EnumSet<RestrictedCapability>,
    ) -> Self {
        Self {
            unrestricted,
            misfiled: EnumSet::empty(),
            restricted,
        }
    }

    /// Returns the capabilities that aren't restricted, such as `internetClient`.
    #[must_use]
    #[inline]
    pub const fn unrestricted(&self) -> EnumSet<Capability> {
        self.unrestricted
    }

    /// Returns the restricted capabilities, such as `runFullTrust`, including any that a manifest
    /// listed under `Capabilities`.
    #[must_use]
    #[inline]
    pub fn restricted(&self) -> EnumSet<RestrictedCapability> {
        self.restricted | self.misfiled
    }

    /// Adds a capability. Returns whether it was newly added.
    #[inline]
    pub fn insert(&mut self, capability: Capability) -> bool {
        self.unrestricted.insert(capability)
    }

    /// Adds a restricted capability. Returns whether it was newly added.
    pub fn insert_restricted(&mut self, capability: RestrictedCapability) -> bool {
        // A misfiled capability stays where it is, as adding it to the restricted list would stop
        // that list being inherited from the root
        !self.misfiled.contains(capability) && self.restricted.insert(capability)
    }

    /// Removes a capability. Returns whether it was present.
    #[inline]
    pub fn remove(&mut self, capability: Capability) -> bool {
        self.unrestricted.remove(capability)
    }

    /// Removes a restricted capability. Returns whether it was present.
    pub fn remove_restricted(&mut self, capability: RestrictedCapability) -> bool {
        // Not short-circuiting, as a capability can be in both lists
        self.misfiled.remove(capability) | self.restricted.remove(capability)
    }

    /// Returns `true` if there are no capabilities and no restricted capabilities.
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.unrestricted.is_empty() && self.misfiled.is_empty() && self.restricted.is_empty()
    }

    /// Returns these capabilities, with each list that is empty taken from `fallback`.
    ///
    /// This is how an installer's capabilities combine with the capabilities at the root of a
    /// manifest, as each list is inherited on its own. A restricted capability that a manifest
    /// listed under `Capabilities` is inherited with that list.
    ///
    /// # Examples
    ///
    /// ```
    /// use winget_types::{
    ///     enumset::EnumSet,
    ///     installer::{Capabilities, Capability, RestrictedCapability},
    /// };
    ///
    /// let installer = Capabilities::new(Capability::Webcam.into(), EnumSet::empty());
    /// let root = Capabilities::new(
    ///     Capability::InternetClient.into(),
    ///     RestrictedCapability::RunFullTrust.into(),
    /// );
    ///
    /// assert_eq!(
    ///     installer.or(root),
    ///     Capabilities::new(
    ///         Capability::Webcam.into(),
    ///         RestrictedCapability::RunFullTrust.into()
    ///     )
    /// );
    /// ```
    #[must_use]
    pub fn or(mut self, fallback: Self) -> Self {
        if self.unrestricted.is_empty() && self.misfiled.is_empty() {
            self.unrestricted = fallback.unrestricted;
            self.misfiled = fallback.misfiled;
        }

        if self.restricted.is_empty() {
            self.restricted = fallback.restricted;
        }

        self
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Capabilities {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        /// The `Capabilities` list, which includes the misfiled restricted capabilities.
        struct List(Capabilities);

        impl List {
            fn is_empty(&self) -> bool {
                self.0.unrestricted.is_empty() && self.0.misfiled.is_empty()
            }
        }

        impl serde::Serialize for List {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                serializer.collect_seq(
                    self.0
                        .unrestricted
                        .iter()
                        .map(Capability::as_str)
                        .chain(self.0.misfiled.iter().map(RestrictedCapability::as_str)),
                )
            }
        }

        #[derive(serde::Serialize)]
        #[serde(rename_all = "PascalCase")]
        struct Repr {
            #[serde(skip_serializing_if = "List::is_empty")]
            capabilities: List,

            #[serde(skip_serializing_if = "EnumSet::is_empty")]
            restricted_capabilities: EnumSet<RestrictedCapability>,
        }

        Repr {
            capabilities: List(*self),
            restricted_capabilities: self.restricted,
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Capabilities {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use alloc::vec::Vec;

        /// A name in the `Capabilities` list, which may be a restricted capability.
        enum ListedCapability {
            Unrestricted(Capability),
            Restricted(RestrictedCapability),
        }

        impl FromStr for ListedCapability {
            type Err = CapabilityError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                // No name is in both enums, so the order doesn't matter
                s.parse()
                    .map(Self::Unrestricted)
                    .or_else(|_| s.parse().map(Self::Restricted))
            }
        }

        impl<'de> serde::Deserialize<'de> for ListedCapability {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                crate::utils::deserialize_from_str(deserializer)
            }
        }

        #[derive(serde::Deserialize)]
        #[serde(rename_all = "PascalCase")]
        struct Repr {
            #[serde(
                default,
                deserialize_with = "crate::utils::deserialize_null_as_default"
            )]
            capabilities: Vec<ListedCapability>,

            #[serde(
                default,
                deserialize_with = "crate::utils::deserialize_null_as_default"
            )]
            restricted_capabilities: EnumSet<RestrictedCapability>,
        }

        let repr = Repr::deserialize(deserializer)?;

        let mut capabilities = Self {
            unrestricted: EnumSet::empty(),
            misfiled: EnumSet::empty(),
            restricted: repr.restricted_capabilities,
        };

        for capability in repr.capabilities {
            match capability {
                ListedCapability::Unrestricted(capability) => {
                    capabilities.unrestricted.insert(capability);
                }
                ListedCapability::Restricted(capability) => {
                    capabilities.misfiled.insert(capability);
                }
            }
        }

        Ok(capabilities)
    }
}

#[cfg(test)]
mod tests {
    use enumset::EnumSet;

    use super::Capabilities;
    use crate::installer::{Capability, RestrictedCapability};

    #[test]
    fn or_takes_each_empty_list_from_fallback() {
        let own = Capabilities {
            unrestricted: Capability::Webcam.into(),
            ..Capabilities::default()
        };
        let fallback = Capabilities {
            unrestricted: Capability::InternetClient.into(),
            restricted: RestrictedCapability::RunFullTrust.into(),
            ..Capabilities::default()
        };

        assert_eq!(
            own.or(fallback),
            Capabilities {
                unrestricted: Capability::Webcam.into(),
                restricted: RestrictedCapability::RunFullTrust.into(),
                ..Capabilities::default()
            }
        );
    }

    #[test]
    fn or_treats_misfiled_as_part_of_the_capabilities_list() {
        let own = Capabilities {
            misfiled: RestrictedCapability::RunFullTrust.into(),
            ..Capabilities::default()
        };
        let fallback = Capabilities {
            unrestricted: Capability::InternetClient.into(),
            misfiled: RestrictedCapability::UnvirtualizedResources.into(),
            restricted: RestrictedCapability::PackageManagement.into(),
        };

        assert_eq!(
            own.or(fallback),
            Capabilities {
                unrestricted: EnumSet::empty(),
                misfiled: RestrictedCapability::RunFullTrust.into(),
                restricted: RestrictedCapability::PackageManagement.into(),
            }
        );
        assert_eq!(Capabilities::default().or(fallback), fallback);
    }

    #[test]
    fn new_and_accessors() {
        let capabilities = Capabilities::new(
            Capability::InternetClient.into(),
            RestrictedCapability::RunFullTrust.into(),
        );

        assert_eq!(capabilities.unrestricted(), Capability::InternetClient);
        assert_eq!(
            capabilities.restricted(),
            RestrictedCapability::RunFullTrust
        );
        assert!(!capabilities.is_empty());
        assert!(Capabilities::default().is_empty());
    }

    #[test]
    fn restricted_includes_misfiled() {
        let capabilities = Capabilities {
            misfiled: RestrictedCapability::RunFullTrust.into(),
            restricted: RestrictedCapability::PackageManagement.into(),
            ..Capabilities::default()
        };

        assert_eq!(
            capabilities.restricted(),
            RestrictedCapability::RunFullTrust | RestrictedCapability::PackageManagement
        );
        assert!(!capabilities.is_empty());
    }

    #[test]
    fn insert_and_remove() {
        let mut capabilities = Capabilities::default();

        assert!(capabilities.insert(Capability::Webcam));
        assert!(!capabilities.insert(Capability::Webcam));
        assert!(capabilities.insert_restricted(RestrictedCapability::RunFullTrust));
        assert!(!capabilities.insert_restricted(RestrictedCapability::RunFullTrust));
        assert_eq!(
            capabilities,
            Capabilities::new(
                Capability::Webcam.into(),
                RestrictedCapability::RunFullTrust.into()
            )
        );

        assert!(capabilities.remove(Capability::Webcam));
        assert!(!capabilities.remove(Capability::Webcam));
        assert!(capabilities.remove_restricted(RestrictedCapability::RunFullTrust));
        assert!(!capabilities.remove_restricted(RestrictedCapability::RunFullTrust));
        assert!(capabilities.is_empty());
    }

    #[test]
    fn insert_restricted_leaves_a_misfiled_capability_in_place() {
        // Adding it to the restricted list would stop that list being inherited from the root
        let misfiled = Capabilities {
            misfiled: RestrictedCapability::RunFullTrust.into(),
            ..Capabilities::default()
        };
        let mut capabilities = misfiled;

        assert!(!capabilities.insert_restricted(RestrictedCapability::RunFullTrust));
        assert_eq!(capabilities, misfiled);
    }

    #[test]
    fn remove_restricted_removes_a_misfiled_capability() {
        let mut capabilities = Capabilities {
            misfiled: RestrictedCapability::RunFullTrust.into(),
            restricted: RestrictedCapability::RunFullTrust.into(),
            ..Capabilities::default()
        };

        assert!(capabilities.remove_restricted(RestrictedCapability::RunFullTrust));
        assert!(capabilities.is_empty());
    }

    #[cfg(feature = "serde")]
    const MISFILED: &str = indoc::indoc! {"
        Capabilities:
        - internetClient
        - packageManagement
        - runFullTrust
        RestrictedCapabilities:
        - runFullTrust
        - unvirtualizedResources
    "};

    #[cfg(feature = "serde")]
    #[test]
    fn misfiled_restricted_capabilities_stay_in_the_capabilities_list() {
        let capabilities = serde_yaml::from_str::<Capabilities>(MISFILED).unwrap();

        assert_eq!(
            capabilities,
            Capabilities {
                unrestricted: Capability::InternetClient.into(),
                misfiled: RestrictedCapability::PackageManagement
                    | RestrictedCapability::RunFullTrust,
                restricted: RestrictedCapability::RunFullTrust
                    | RestrictedCapability::UnvirtualizedResources,
            }
        );
        assert_eq!(serde_yaml::to_string(&capabilities).unwrap(), MISFILED);
    }

    #[cfg(feature = "serde")]
    #[rstest::rstest]
    #[case::unknown("Capabilities: [notACapability]")]
    #[case::unknown_restricted("RestrictedCapabilities: [notACapability]")]
    fn unknown_capabilities_are_rejected(#[case] yaml: &str) {
        use alloc::string::ToString;

        let error = serde_yaml::from_str::<Capabilities>(yaml)
            .unwrap_err()
            .to_string();

        assert!(
            error.contains(r#""notACapability" is not a known capability"#),
            "{error}"
        );
    }
}

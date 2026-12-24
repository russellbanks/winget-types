#[cfg(feature = "serde")]
use core::str::FromStr;

use enumset::EnumSet;
#[cfg(feature = "serde")]
use enumset::EnumSetType;

#[cfg(feature = "serde")]
use super::ParseCapabilityError;
use super::{Capability, RestrictedCapability};

/// The capabilities and restricted capabilities of an MSIX package.
///
/// In a manifest these are the separate `Capabilities` and `RestrictedCapabilities` lists.
///
/// Some manifests list restricted capabilities such as `runFullTrust` under `Capabilities`, or
/// others such as `internetClient` under `RestrictedCapabilities`, which the schema allows.
/// [`restricted`](Self::restricted) and [`unrestricted`](Self::unrestricted) return each capability
/// by what it is, but it's written back where it was, since WinGet inherits it with the list it's
/// in. Moving it could change what an installer inherits from the root of its manifest.
/// [`InstallerManifest::flatten`] and [`InstallerManifest::optimize`] move it to the right list once
/// each installer has all of its own capabilities.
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
    pub(in crate::manifests::installer) misfiled_restricted: EnumSet<RestrictedCapability>,

    /// The `RestrictedCapabilities` list, apart from any capabilities in it that aren't restricted.
    pub(in crate::manifests::installer) restricted: EnumSet<RestrictedCapability>,

    /// The capabilities in the `RestrictedCapabilities` list that aren't restricted.
    pub(in crate::manifests::installer) misfiled_unrestricted: EnumSet<Capability>,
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
            misfiled_restricted: EnumSet::empty(),
            restricted,
            misfiled_unrestricted: EnumSet::empty(),
        }
    }

    /// Returns the capabilities that aren't restricted, such as `internetClient`, including any that
    /// a manifest listed under `RestrictedCapabilities`.
    #[must_use]
    #[inline]
    pub fn unrestricted(&self) -> EnumSet<Capability> {
        self.unrestricted | self.misfiled_unrestricted
    }

    /// Returns the restricted capabilities, such as `runFullTrust`, including any that a manifest
    /// listed under `Capabilities`.
    #[must_use]
    #[inline]
    pub fn restricted(&self) -> EnumSet<RestrictedCapability> {
        self.restricted | self.misfiled_restricted
    }

    /// Adds a capability. Returns whether it was newly added.
    pub fn insert(&mut self, capability: Capability) -> bool {
        // A misfiled capability stays where it is, as adding it to the other list would stop that
        // list being inherited from the root
        !self.misfiled_unrestricted.contains(capability) && self.unrestricted.insert(capability)
    }

    /// Adds a restricted capability. Returns whether it was newly added.
    pub fn insert_restricted(&mut self, capability: RestrictedCapability) -> bool {
        // A misfiled capability stays where it is, as in `insert`
        !self.misfiled_restricted.contains(capability) && self.restricted.insert(capability)
    }

    /// Removes a capability. Returns whether it was present.
    pub fn remove(&mut self, capability: Capability) -> bool {
        // Not short-circuiting, as a capability can be in both lists
        self.misfiled_unrestricted.remove(capability) | self.unrestricted.remove(capability)
    }

    /// Removes a restricted capability. Returns whether it was present.
    pub fn remove_restricted(&mut self, capability: RestrictedCapability) -> bool {
        // Not short-circuiting, as a capability can be in both lists
        self.misfiled_restricted.remove(capability) | self.restricted.remove(capability)
    }

    /// Returns `true` if there are no capabilities and no restricted capabilities.
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.unrestricted().is_empty() && self.restricted().is_empty()
    }

    /// Returns these capabilities, with each list that is empty taken from `fallback`.
    ///
    /// This is how an installer's capabilities combine with the capabilities at the root of a
    /// manifest, as each list is inherited on its own. A capability that a manifest listed under the
    /// other key is inherited with the list it's in.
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
        if self.unrestricted.is_empty() && self.misfiled_restricted.is_empty() {
            self.unrestricted = fallback.unrestricted;
            self.misfiled_restricted = fallback.misfiled_restricted;
        }

        if self.restricted.is_empty() && self.misfiled_unrestricted.is_empty() {
            self.restricted = fallback.restricted;
            self.misfiled_unrestricted = fallback.misfiled_unrestricted;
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
        /// One of the two lists, with its own capabilities followed by the misfiled ones.
        struct List<T: EnumSetType, M: EnumSetType>(EnumSet<T>, EnumSet<M>);

        impl<T: EnumSetType, M: EnumSetType> List<T, M> {
            fn is_empty(&self) -> bool {
                self.0.is_empty() && self.1.is_empty()
            }
        }

        impl<T, M> serde::Serialize for List<T, M>
        where
            T: EnumSetType + serde::Serialize,
            M: EnumSetType + serde::Serialize,
        {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                use serde::ser::SerializeSeq;

                let mut list = serializer.serialize_seq(Some(self.0.len() + self.1.len()))?;
                for capability in self.0 {
                    list.serialize_element(&capability)?;
                }
                for capability in self.1 {
                    list.serialize_element(&capability)?;
                }
                list.end()
            }
        }

        #[derive(serde::Serialize)]
        #[serde(rename_all = "PascalCase")]
        struct Repr {
            #[serde(skip_serializing_if = "List::is_empty")]
            capabilities: List<Capability, RestrictedCapability>,

            #[serde(skip_serializing_if = "List::is_empty")]
            restricted_capabilities: List<RestrictedCapability, Capability>,
        }

        Repr {
            capabilities: List(self.unrestricted, self.misfiled_restricted),
            restricted_capabilities: List(self.restricted, self.misfiled_unrestricted),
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

        /// A name in either list, which may belong in the other one.
        enum ListedCapability {
            Unrestricted(Capability),
            Restricted(RestrictedCapability),
        }

        impl FromStr for ListedCapability {
            type Err = ParseCapabilityError;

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
            restricted_capabilities: Vec<ListedCapability>,
        }

        let repr = Repr::deserialize(deserializer)?;

        let mut capabilities = Self::default();

        for capability in repr.capabilities {
            match capability {
                ListedCapability::Unrestricted(capability) => {
                    capabilities.unrestricted.insert(capability);
                }
                ListedCapability::Restricted(capability) => {
                    capabilities.misfiled_restricted.insert(capability);
                }
            }
        }

        for capability in repr.restricted_capabilities {
            match capability {
                ListedCapability::Unrestricted(capability) => {
                    capabilities.misfiled_unrestricted.insert(capability);
                }
                ListedCapability::Restricted(capability) => {
                    capabilities.restricted.insert(capability);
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
            misfiled_restricted: RestrictedCapability::RunFullTrust.into(),
            ..Capabilities::default()
        };
        let fallback = Capabilities {
            unrestricted: Capability::InternetClient.into(),
            misfiled_restricted: RestrictedCapability::UnvirtualizedResources.into(),
            restricted: RestrictedCapability::PackageManagement.into(),
            ..Capabilities::default()
        };

        assert_eq!(
            own.or(fallback),
            Capabilities {
                misfiled_restricted: RestrictedCapability::RunFullTrust.into(),
                restricted: RestrictedCapability::PackageManagement.into(),
                ..Capabilities::default()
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
            misfiled_restricted: RestrictedCapability::RunFullTrust.into(),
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
            misfiled_restricted: RestrictedCapability::RunFullTrust.into(),
            ..Capabilities::default()
        };
        let mut capabilities = misfiled;

        assert!(!capabilities.insert_restricted(RestrictedCapability::RunFullTrust));
        assert_eq!(capabilities, misfiled);
    }

    #[test]
    fn remove_restricted_removes_a_misfiled_capability() {
        let mut capabilities = Capabilities {
            misfiled_restricted: RestrictedCapability::RunFullTrust.into(),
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
                misfiled_restricted: RestrictedCapability::PackageManagement
                    | RestrictedCapability::RunFullTrust,
                restricted: RestrictedCapability::RunFullTrust
                    | RestrictedCapability::UnvirtualizedResources,
                ..Capabilities::default()
            }
        );
        assert_eq!(serde_yaml::to_string(&capabilities).unwrap(), MISFILED);
    }

    #[cfg(feature = "serde")]
    const MISFILED_UNRESTRICTED: &str = indoc::indoc! {"
        Capabilities:
        - webcam
        RestrictedCapabilities:
        - runFullTrust
        - internetClient
        - webcam
    "};

    #[cfg(feature = "serde")]
    #[test]
    fn misfiled_unrestricted_capabilities_stay_in_the_restricted_list() {
        let capabilities = serde_yaml::from_str::<Capabilities>(MISFILED_UNRESTRICTED).unwrap();

        assert_eq!(
            capabilities.unrestricted(),
            Capability::InternetClient | Capability::Webcam
        );
        assert_eq!(
            capabilities.restricted(),
            RestrictedCapability::RunFullTrust
        );
        assert_eq!(
            serde_yaml::to_string(&capabilities).unwrap(),
            MISFILED_UNRESTRICTED
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn insert_and_remove_a_misfiled_unrestricted_capability() {
        let misfiled =
            serde_yaml::from_str::<Capabilities>("RestrictedCapabilities: [webcam]").unwrap();
        let mut capabilities = misfiled;

        assert!(!capabilities.is_empty());

        // Adding it to the `Capabilities` list would stop that list being inherited from the root
        assert!(!capabilities.insert(Capability::Webcam));
        assert_eq!(capabilities, misfiled);

        assert!(capabilities.remove(Capability::Webcam));
        assert!(capabilities.is_empty());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn or_treats_misfiled_unrestricted_as_part_of_the_restricted_list() {
        let own = serde_yaml::from_str::<Capabilities>("RestrictedCapabilities: [webcam]").unwrap();
        let fallback = serde_yaml::from_str::<Capabilities>(
            "{Capabilities: [microphone], RestrictedCapabilities: [runFullTrust, internetClient]}",
        )
        .unwrap();

        let merged = own.or(fallback);

        assert_eq!(
            merged.unrestricted(),
            Capability::Microphone | Capability::Webcam
        );
        assert_eq!(merged.restricted(), EnumSet::empty());
        assert_eq!(Capabilities::default().or(fallback), fallback);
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
            error.contains("unknown capability `notACapability`"),
            "{error}"
        );
    }
}

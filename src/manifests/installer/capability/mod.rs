mod restricted;

use core::{fmt, str::FromStr};

use heapless::String;
pub use restricted::RestrictedCapability;
use thiserror::Error;

/// A capability declared by an MSIX or AppX package.
///
/// Capabilities that aren't named variants, such as custom capabilities or capabilities added to
/// Windows after this version of the crate, parse as [`Capability::Unknown`].
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[non_exhaustive]
pub enum Capability {
    Activity,
    AllJoyn,
    Appointments,
    BackgroundMediaPlayback,
    BlockedChatMessages,
    Bluetooth,
    BluetoothGenericAttributeProfile,
    BluetoothRfcomm,
    Chat,
    CodeGeneration,
    Contacts,
    GazeInput,
    GlobalMediaControl,
    GraphicsCapture,
    GraphicsCaptureProgrammatic,
    GraphicsCaptureWithoutBorder,
    HumanInterfaceDevice,
    HumanPresence,
    InternetClient,
    InternetClientServer,
    Location,
    LowLevel,
    LowLevelDevices,
    Microphone,
    MusicLibrary,
    Objects3D,
    OfflineMapsManagement,
    Optical,
    PhoneCall,
    PhoneCallHistoryPublic,
    PicturesLibrary,
    PointOfService,
    PrivateNetworkClientServer,
    Proximity,
    Radios,
    RecordedCallsFolder,
    RemoteSystem,
    RemovableStorage,
    SerialCommunication,
    SpatialPerception,
    SystemAiModels,
    SystemManagement,
    Usb,
    UserAccountInformation,
    UserDataTasks,
    UserNotificationListener,
    VideosLibrary,
    VoipCall,
    Webcam,
    WiFiControl,
    /// A capability without a named variant, such as a custom capability.
    Unknown(UnknownCapability),
}

impl Capability {
    /// The maximum length of a capability, in characters.
    pub const MAX_LEN: usize = 40;

    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Activity => "activity",
            Self::AllJoyn => "allJoyn",
            Self::Appointments => "appointments",
            Self::BackgroundMediaPlayback => "backgroundMediaPlayback",
            Self::BlockedChatMessages => "blockedChatMessages",
            Self::Bluetooth => "bluetooth",
            Self::BluetoothGenericAttributeProfile => "bluetooth.genericAttributeProfile",
            Self::BluetoothRfcomm => "bluetooth.rfcomm",
            Self::Chat => "chat",
            Self::CodeGeneration => "codeGeneration",
            Self::Contacts => "contacts",
            Self::GazeInput => "gazeInput",
            Self::GlobalMediaControl => "globalMediaControl",
            Self::GraphicsCapture => "graphicsCapture",
            Self::GraphicsCaptureProgrammatic => "graphicsCaptureProgrammatic",
            Self::GraphicsCaptureWithoutBorder => "graphicsCaptureWithoutBorder",
            Self::HumanInterfaceDevice => "humaninterfacedevice",
            Self::HumanPresence => "humanPresence",
            Self::InternetClient => "internetClient",
            Self::InternetClientServer => "internetClientServer",
            Self::Location => "location",
            Self::LowLevel => "lowLevel",
            Self::LowLevelDevices => "lowLevelDevices",
            Self::Microphone => "microphone",
            Self::MusicLibrary => "musicLibrary",
            Self::Objects3D => "objects3D",
            Self::OfflineMapsManagement => "offlineMapsManagement",
            Self::Optical => "optical",
            Self::PhoneCall => "phoneCall",
            Self::PhoneCallHistoryPublic => "phoneCallHistoryPublic",
            Self::PicturesLibrary => "picturesLibrary",
            Self::PointOfService => "pointOfService",
            Self::PrivateNetworkClientServer => "privateNetworkClientServer",
            Self::Proximity => "proximity",
            Self::Radios => "radios",
            Self::RecordedCallsFolder => "recordedCallsFolder",
            Self::RemoteSystem => "remoteSystem",
            Self::RemovableStorage => "removableStorage",
            Self::SerialCommunication => "serialcommunication",
            Self::SpatialPerception => "spatialPerception",
            Self::SystemAiModels => "systemAIModels",
            Self::SystemManagement => "systemManagement",
            Self::Usb => "usb",
            Self::UserAccountInformation => "userAccountInformation",
            Self::UserDataTasks => "userDataTasks",
            Self::UserNotificationListener => "userNotificationListener",
            Self::VideosLibrary => "videosLibrary",
            Self::VoipCall => "voipCall",
            Self::Webcam => "webcam",
            Self::WiFiControl => "wiFiControl",
            Self::Unknown(unknown) => unknown.as_str(),
        }
    }
}

/// A capability that has no named variant in [`Capability`] or [`RestrictedCapability`].
///
/// This holds custom capabilities, such as `CompanyName.capabilityName_PublisherID`, and
/// capabilities added to Windows after this version of the crate.
///
/// It can only be created by parsing a [`Capability`] or [`RestrictedCapability`], so it is never
/// empty, never longer than 40 characters, only contains ASCII letters, digits, `-`, `_` and `.`,
/// and is never the name of a named variant of the enum it was parsed as.
///
/// Those are the only characters that the AppxManifest schemas allow in a general, device,
/// restricted or custom capability name.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct UnknownCapability(String<{ Capability::MAX_LEN }>);

impl UnknownCapability {
    /// Validates a capability that didn't match a named variant.
    fn new(capability: &str) -> Result<Self, CapabilityError> {
        if capability.is_empty() {
            return Err(CapabilityError::Empty);
        }

        if let Some(invalid) = capability
            .chars()
            .find(|&char| !(char.is_ascii_alphanumeric() || matches!(char, '-' | '_' | '.')))
        {
            return Err(CapabilityError::InvalidCharacter(invalid));
        }

        // Every character is ASCII at this point, so the byte length is the character length
        capability
            .parse::<String<{ Capability::MAX_LEN }>>()
            .map(Self)
            .map_err(|_| CapabilityError::TooLong(capability.len()))
    }

    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for UnknownCapability {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for UnknownCapability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

impl AsRef<str> for Capability {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum CapabilityError {
    #[error("Capability must not be empty")]
    Empty,
    #[error(
        "Capability must not have more than {} characters but has {_0}",
        Capability::MAX_LEN
    )]
    TooLong(usize),
    #[error(
        "Capability must only contain ASCII letters, digits, '-', '_' and '.' but contains {_0:?}"
    )]
    InvalidCharacter(char),
}

impl FromStr for Capability {
    type Err = CapabilityError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "activity" => Ok(Self::Activity),
            "allJoyn" => Ok(Self::AllJoyn),
            "appointments" => Ok(Self::Appointments),
            "backgroundMediaPlayback" => Ok(Self::BackgroundMediaPlayback),
            "blockedChatMessages" => Ok(Self::BlockedChatMessages),
            "bluetooth" => Ok(Self::Bluetooth),
            "bluetooth.genericAttributeProfile" => Ok(Self::BluetoothGenericAttributeProfile),
            "bluetooth.rfcomm" => Ok(Self::BluetoothRfcomm),
            "chat" => Ok(Self::Chat),
            "codeGeneration" => Ok(Self::CodeGeneration),
            "contacts" => Ok(Self::Contacts),
            "gazeInput" => Ok(Self::GazeInput),
            "globalMediaControl" => Ok(Self::GlobalMediaControl),
            "graphicsCapture" => Ok(Self::GraphicsCapture),
            "graphicsCaptureProgrammatic" => Ok(Self::GraphicsCaptureProgrammatic),
            "graphicsCaptureWithoutBorder" => Ok(Self::GraphicsCaptureWithoutBorder),
            "humaninterfacedevice" => Ok(Self::HumanInterfaceDevice),
            "humanPresence" => Ok(Self::HumanPresence),
            "internetClient" => Ok(Self::InternetClient),
            "internetClientServer" => Ok(Self::InternetClientServer),
            "location" => Ok(Self::Location),
            "lowLevel" => Ok(Self::LowLevel),
            "lowLevelDevices" => Ok(Self::LowLevelDevices),
            "microphone" => Ok(Self::Microphone),
            "musicLibrary" => Ok(Self::MusicLibrary),
            "objects3D" => Ok(Self::Objects3D),
            "offlineMapsManagement" => Ok(Self::OfflineMapsManagement),
            "optical" => Ok(Self::Optical),
            "phoneCall" => Ok(Self::PhoneCall),
            "phoneCallHistoryPublic" => Ok(Self::PhoneCallHistoryPublic),
            "picturesLibrary" => Ok(Self::PicturesLibrary),
            "pointOfService" => Ok(Self::PointOfService),
            "privateNetworkClientServer" => Ok(Self::PrivateNetworkClientServer),
            "proximity" => Ok(Self::Proximity),
            "radios" => Ok(Self::Radios),
            "recordedCallsFolder" => Ok(Self::RecordedCallsFolder),
            "remoteSystem" => Ok(Self::RemoteSystem),
            "removableStorage" => Ok(Self::RemovableStorage),
            "serialcommunication" => Ok(Self::SerialCommunication),
            "spatialPerception" => Ok(Self::SpatialPerception),
            "systemAIModels" => Ok(Self::SystemAiModels),
            "systemManagement" => Ok(Self::SystemManagement),
            "usb" => Ok(Self::Usb),
            "userAccountInformation" => Ok(Self::UserAccountInformation),
            "userDataTasks" => Ok(Self::UserDataTasks),
            "userNotificationListener" => Ok(Self::UserNotificationListener),
            "videosLibrary" => Ok(Self::VideosLibrary),
            "voipCall" => Ok(Self::VoipCall),
            "webcam" => Ok(Self::Webcam),
            "wiFiControl" => Ok(Self::WiFiControl),
            _ => UnknownCapability::new(s).map(Self::Unknown),
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Capability {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.as_str().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Capability {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct CapabilityVisitor;

        impl serde::de::Visitor<'_> for CapabilityVisitor {
            type Value = Capability;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a capability string")
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                value.parse::<Self::Value>().map_err(E::custom)
            }

            fn visit_bytes<E>(self, value: &[u8]) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                let utf8 = core::str::from_utf8(value).map_err(E::custom)?;
                self.visit_str(utf8)
            }
        }

        deserializer.deserialize_str(CapabilityVisitor)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{Capability, CapabilityError};

    #[rstest]
    #[case("musicLibrary")]
    #[case("picturesLibrary")]
    #[case("videosLibrary")]
    #[case("removableStorage")]
    #[case("internetClient")]
    #[case("internetClientServer")]
    #[case("privateNetworkClientServer")]
    #[case("contacts")]
    #[case("codeGeneration")]
    #[case("allJoyn")]
    #[case("phoneCall")]
    #[case("phoneCallHistoryPublic")]
    #[case("recordedCallsFolder")]
    #[case("userAccountInformation")]
    #[case("objects3D")]
    #[case("offlineMapsManagement")]
    #[case("chat")]
    #[case("blockedChatMessages")]
    #[case("lowLevelDevices")]
    #[case("systemManagement")]
    #[case("systemAIModels")]
    #[case("backgroundMediaPlayback")]
    #[case("remoteSystem")]
    #[case("spatialPerception")]
    #[case("globalMediaControl")]
    #[case("graphicsCapture")]
    #[case("graphicsCaptureWithoutBorder")]
    #[case("graphicsCaptureProgrammatic")]
    #[case("userDataTasks")]
    #[case("userNotificationListener")]
    fn valid_general_capability(#[case] capability: &str) {
        let parsed = capability.parse::<Capability>().unwrap();
        assert!(!matches!(parsed, Capability::Unknown(_)));
        assert_eq!(parsed.as_str(), capability);
    }

    #[rstest]
    #[case("location")]
    #[case("microphone")]
    #[case("proximity")]
    #[case("webcam")]
    #[case("usb")]
    #[case("humaninterfacedevice")]
    #[case("pointOfService")]
    #[case("bluetooth")]
    #[case("bluetooth.genericAttributeProfile")]
    #[case("bluetooth.rfcomm")]
    #[case("wiFiControl")]
    #[case("radios")]
    #[case("optical")]
    #[case("activity")]
    #[case("humanPresence")]
    #[case("serialcommunication")]
    #[case("gazeInput")]
    #[case("lowLevel")]
    fn valid_device_capability(#[case] capability: &str) {
        let parsed = capability.parse::<Capability>().unwrap();
        assert!(!matches!(parsed, Capability::Unknown(_)));
        assert_eq!(parsed.as_str(), capability);
    }

    #[test]
    fn invalid_capability() {
        assert_eq!("".parse::<Capability>().err(), Some(CapabilityError::Empty));
    }

    #[rstest]
    #[case("Contoso.customCapability_8wekyb3d8bbwe")]
    #[case("futureCapability")]
    #[case("isolatedWin32-futureCapability")]
    // Device capabilities can be GUIDs
    #[case("0a1b2c3d-0000-1111-2222-333344445555")]
    // A restricted capability is unknown to `Capability`
    #[case("runFullTrust")]
    fn unknown_capability_is_preserved(#[case] capability: &str) {
        let parsed = capability.parse::<Capability>().unwrap();
        assert!(matches!(&parsed, Capability::Unknown(unknown) if unknown.as_str() == capability));
        assert_eq!(parsed.as_str(), capability);
        assert_eq!(alloc::format!("{parsed}"), capability);
    }

    #[test]
    fn length_limit() {
        let max = "a".repeat(Capability::MAX_LEN);
        assert_eq!(max.parse::<Capability>().unwrap().as_str(), max);

        let too_long = "a".repeat(Capability::MAX_LEN + 1);
        assert_eq!(
            too_long.parse::<Capability>().err(),
            Some(CapabilityError::TooLong(Capability::MAX_LEN + 1))
        );
    }

    #[rstest]
    #[case("caf\u{e9}", '\u{e9}')]
    // 13 characters but 39 bytes, so it fits in the buffer and must be rejected by character
    #[case(&"\u{4e2d}".repeat(13), '\u{4e2d}')]
    #[case("internet client", ' ')]
    #[case("Contoso/capability", '/')]
    #[case("capability@contoso", '@')]
    fn disallowed_character(#[case] capability: &str, #[case] invalid: char) {
        assert_eq!(
            capability.parse::<Capability>().err(),
            Some(CapabilityError::InvalidCharacter(invalid))
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn unknown_capability_round_trips_through_yaml() {
        use alloc::collections::BTreeSet;

        let yaml = "- internetClient\n- Contoso.customCapability_8wekyb3d8bbwe\n";
        let capabilities = serde_yaml::from_str::<BTreeSet<Capability>>(yaml).unwrap();
        assert!(capabilities.contains(&Capability::InternetClient));
        assert_eq!(serde_yaml::to_string(&capabilities).unwrap(), yaml);
    }
}

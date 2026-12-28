use crate::common::open_enum;
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// The data format of a source, flow or receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Format {
    /// Video
    #[serde(rename = "urn:x-nmos:format:video")]
    Video,
    /// Audio
    #[serde(rename = "urn:x-nmos:format:audio")]
    Audio,
    /// Data, e.g. SDI ancillary data or IS-07 events
    #[serde(rename = "urn:x-nmos:format:data")]
    Data,
    /// Multiplexed, e.g. SMPTE ST 2022-6
    #[serde(rename = "urn:x-nmos:format:mux")]
    Mux,
}

open_enum! {
    /// The transport used by a sender or accepted by a receiver.
    Transport {
        /// RTP, either unicast or multicast:
        Rtp = "urn:x-nmos:transport:rtp",
        /// RTP multicast:
        RtpMulticast = "urn:x-nmos:transport:rtp.mcast",
        /// RTP unicast:
        RtpUnicast = "urn:x-nmos:transport:rtp.ucast",
        /// MPEG-DASH:
        Dash = "urn:x-nmos:transport:dash",
        /// MQTT:
        Mqtt = "urn:x-nmos:transport:mqtt",
        /// WebSocket:
        WebSocket = "urn:x-nmos:transport:websocket",
        /// NDI:
        Ndi = "urn:x-nmos:transport:ndi",
        /// USB:
        Usb = "urn:x-nmos:transport:usb",
    }
}

open_enum! {
    /// The type of a device.
    DeviceType {
        /// Generic device:
        Generic = "urn:x-nmos:device:generic",
        /// Pipeline device:
        Pipeline = "urn:x-nmos:device:pipeline",
    }
}

open_enum! {
    /// The type of a control endpoint exposed by a device.
    ControlType {
        /// IS-05 Connection API v1.0:
        ConnectionV1_0 = "urn:x-nmos:control:sr-ctrl/v1.0",
        /// IS-05 Connection API v1.1:
        ConnectionV1_1 = "urn:x-nmos:control:sr-ctrl/v1.1",
        /// IS-05 Connection API v1.2:
        ConnectionV1_2 = "urn:x-nmos:control:sr-ctrl/v1.2",
        /// IS-07 Events API v1.0:
        EventsV1_0 = "urn:x-nmos:control:events/v1.0",
        /// IS-08 Channel Mapping API v1.0:
        ChannelMappingV1_0 = "urn:x-nmos:control:cm-ctrl/v1.0",
        /// IS-12 Control Protocol v1.0:
        ControlProtocolV1_0 = "urn:x-nmos:control:ncp/v1.0",
        /// IS-14 Configuration API v1.0:
        ConfigurationV1_0 = "urn:x-nmos:control:configuration/v1.0",
        /// Manifest base v1.0:
        ManifestBaseV1_0 = "urn:x-nmos:control:manifest-base/v1.0",
    }
}

open_enum! {
    /// A media type, further classifying a [`Format`].
    MediaType {
        /// Uncompressed video:
        VideoRaw = "video/raw",
        /// H.264 video:
        VideoH264 = "video/H264",
        /// VC-2 video:
        VideoVc2 = "video/vc2",
        /// 24 bit linear PCM audio:
        AudioL24 = "audio/L24",
        /// 20 bit linear PCM audio:
        AudioL20 = "audio/L20",
        /// 16 bit linear PCM audio:
        AudioL16 = "audio/L16",
        /// 8 bit linear PCM audio:
        AudioL8 = "audio/L8",
        /// SDI ancillary data:
        SdiAncillary = "video/smpte291",
        /// JSON, e.g. IS-07 events:
        Json = "application/json",
        /// SDI over IP according to SMPTE ST 2022-6:
        Smpte2022_6 = "video/SMPTE2022-6",
    }
}

open_enum! {
    /// The colorspace of a video flow.
    Colorspace {
        /// ITU-R BT.601:
        Bt601 = "BT601",
        /// ITU-R BT.709:
        Bt709 = "BT709",
        /// ITU-R BT.2020:
        Bt2020 = "BT2020",
        /// ITU-R BT.2100:
        Bt2100 = "BT2100",
    }
}

open_enum! {
    /// The transfer characteristic of a video flow.
    TransferCharacteristic {
        /// Standard dynamic range:
        Sdr = "SDR",
        /// Hybrid log-gamma:
        Hlg = "HLG",
        /// Perceptual quantization:
        Pq = "PQ",
    }
}

/// SDR, which applies if the attribute is missing.
impl Default for TransferCharacteristic {
    fn default() -> Self {
        Self::Sdr
    }
}

/// The interlace mode of a video flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum InterlaceMode {
    /// Progressive, which applies if the attribute is missing
    #[default]
    #[serde(rename = "progressive")]
    Progressive,
    /// Interlaced, top field first
    #[serde(rename = "interlaced_tff")]
    InterlacedTopFieldFirst,
    /// Interlaced, bottom field first
    #[serde(rename = "interlaced_bff")]
    InterlacedBottomFieldFirst,
    /// Progressive segmented frame
    #[serde(rename = "interlaced_psf")]
    ProgressiveSegmentedFrame,
}

open_enum! {
    /// The name of a component of a raw video flow.
    ComponentName {
        /// Luma:
        Y = "Y",
        /// Blue-difference chroma:
        Cb = "Cb",
        /// Red-difference chroma:
        Cr = "Cr",
        /// Intensity (ICtCp):
        I = "I",
        /// Blue-yellow chroma (ICtCp):
        Ct = "Ct",
        /// Red-green chroma (ICtCp):
        Cp = "Cp",
        /// Alpha:
        A = "A",
        /// Red:
        R = "R",
        /// Green:
        G = "G",
        /// Blue:
        B = "B",
        /// Depth map:
        DepthMap = "DepthMap",
    }
}

open_enum! {
    /// An audio channel symbol according to VSF TR-03 Appendix A.
    ///
    /// Numbered source channels (`NSC001` to `NSC128`) and undefined channels (`U01` to `U64`) are
    /// represented by `Other`.
    ChannelSymbol {
        /// Left:
        Left = "L",
        /// Right:
        Right = "R",
        /// Center:
        Center = "C",
        /// Low frequency effects:
        LowFrequencyEffects = "LFE",
        /// Left surround:
        LeftSurround = "Ls",
        /// Right surround:
        RightSurround = "Rs",
        /// Left side surround:
        LeftSideSurround = "Lss",
        /// Right side surround:
        RightSideSurround = "Rss",
        /// Left rear surround:
        LeftRearSurround = "Lrs",
        /// Right rear surround:
        RightRearSurround = "Rrs",
        /// Left center:
        LeftCenter = "Lc",
        /// Right center:
        RightCenter = "Rc",
        /// Center surround:
        CenterSurround = "Cs",
        /// Hearing impaired:
        HearingImpaired = "HI",
        /// Visually impaired narrative:
        VisuallyImpairedNarrative = "VIN",
        /// Mono one:
        MonoOne = "M1",
        /// Mono two:
        MonoTwo = "M2",
        /// Left total:
        LeftTotal = "Lt",
        /// Right total:
        RightTotal = "Rt",
        /// Left surround total:
        LeftSurroundTotal = "Lst",
        /// Right surround total:
        RightSurroundTotal = "Rst",
        /// Surround:
        Surround = "S",
    }
}

/// The name of a clock, `clk` followed by a number.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ClockName(String);

/// A string is not a valid [`ClockName`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid clock name: {0:?}")]
pub struct InvalidClockName(String);

impl ClockName {
    /// The name as a string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ClockName {
    type Error = InvalidClockName;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.strip_prefix("clk") {
            Some(n) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => Ok(Self(value)),
            _ => Err(InvalidClockName(value)),
        }
    }
}

impl FromStr for ClockName {
    type Err = InvalidClockName;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.to_owned().try_into()
    }
}

impl From<ClockName> for String {
    fn from(value: ClockName) -> Self {
        value.0
    }
}

impl fmt::Display for ClockName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

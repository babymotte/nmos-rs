use super::{Colorspace, ComponentName, InterlaceMode, MediaType, TransferCharacteristic};
use crate::common::{Extensions, Rational};
use serde::{Deserialize, Serialize};

/// Defines `Flow` and `FlowDetails`, optionally with a dedicated variant for JSON data.
macro_rules! define_flow {
    ($($(#[$json_meta:meta])* $json:ident($json_details:ty))?) => {
        use crate::common::{Extensions, Rational};
        use crate::is_04::shared::{
            CodedAudioFlow, CodedVideoFlow, Format, GenericFlow, MediaType, RawAudioFlow,
            RawVideoFlow, ResourceCore, SdiAncillaryFlow, is_linear_pcm,
        };
        use serde::{
            Deserialize, Deserializer, Serialize, Serializer,
            de::{DeserializeOwned, Error},
        };
        use serde_json::Value;
        use uuid::Uuid;

        /// A concrete representation of the content emanating from a source.
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        pub struct Flow {
            /// Attributes common to all resources
            #[serde(flatten)]
            pub core: ResourceCore,
            /// Number of grains per second, only applicable to periodic flows
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub grain_rate: Option<Rational>,
            /// The source which initially created this flow
            pub source_id: Uuid,
            /// The device which initially created this flow
            pub device_id: Uuid,
            /// The flows which came together to generate this flow
            pub parents: Vec<Uuid>,
            /// Attributes specific to the format and media type
            #[serde(flatten)]
            pub details: FlowDetails,
        }

        impl Flow {
            /// The format of the flow.
            pub fn format(&self) -> Format {
                self.details.format()
            }

            /// The media type of the flow.
            pub fn media_type(&self) -> &MediaType {
                match &self.details {
                    FlowDetails::RawVideo(_) => &MediaType::VideoRaw,
                    FlowDetails::CodedVideo(details) => &details.media_type,
                    FlowDetails::RawAudio(details) => &details.media_type,
                    FlowDetails::CodedAudio(details) => &details.media_type,
                    FlowDetails::SdiAncillary(_) => &MediaType::SdiAncillary,
                    $(FlowDetails::$json(_) => &MediaType::Json,)?
                    FlowDetails::Data(details) | FlowDetails::Mux(details) => &details.media_type,
                }
            }

            /// Attributes not defined by the schema.
            pub fn extensions(&self) -> &Extensions {
                match &self.details {
                    FlowDetails::RawVideo(details) => &details.extensions,
                    FlowDetails::CodedVideo(details) => &details.extensions,
                    FlowDetails::RawAudio(details) => &details.extensions,
                    FlowDetails::CodedAudio(details) => &details.extensions,
                    FlowDetails::SdiAncillary(details) => &details.extensions,
                    $(FlowDetails::$json(details) => &details.extensions,)?
                    FlowDetails::Data(details) | FlowDetails::Mux(details) => &details.extensions,
                }
            }
        }

        /// The attributes of a [`Flow`] which are specific to its format and media type.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum FlowDetails {
            /// Uncompressed video (`video/raw`)
            RawVideo(RawVideoFlow),
            /// Any other video
            CodedVideo(CodedVideoFlow),
            /// Linear PCM audio (`audio/L` followed by the bit depth)
            RawAudio(RawAudioFlow),
            /// Any other audio
            CodedAudio(CodedAudioFlow),
            /// SDI ancillary data (`video/smpte291`)
            SdiAncillary(SdiAncillaryFlow),
            $(
                $(#[$json_meta])*
                $json($json_details),
            )?
            /// Any other data
            Data(GenericFlow),
            /// Multiplexed
            Mux(GenericFlow),
        }

        impl FlowDetails {
            fn format(&self) -> Format {
                match self {
                    Self::RawVideo(_) | Self::CodedVideo(_) => Format::Video,
                    Self::RawAudio(_) | Self::CodedAudio(_) => Format::Audio,
                    $(Self::$json(_) => Format::Data,)?
                    Self::SdiAncillary(_) | Self::Data(_) => Format::Data,
                    Self::Mux(_) => Format::Mux,
                }
            }
        }

        // The variant depends on two attributes, `format` and `media_type`, which serde's derive
        // macros don't support.

        impl Serialize for FlowDetails {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                #[derive(Serialize)]
                struct Tagged<'a, T> {
                    format: Format,
                    /// Only set if the media type is implied by the variant
                    #[serde(skip_serializing_if = "Option::is_none")]
                    media_type: Option<MediaType>,
                    #[serde(flatten)]
                    details: &'a T,
                }

                fn tagged<S: Serializer>(
                    serializer: S,
                    format: Format,
                    media_type: Option<MediaType>,
                    details: &impl Serialize,
                ) -> Result<S::Ok, S::Error> {
                    Tagged {
                        format,
                        media_type,
                        details,
                    }
                    .serialize(serializer)
                }

                let format = self.format();
                match self {
                    Self::RawVideo(d) => tagged(serializer, format, Some(MediaType::VideoRaw), d),
                    Self::CodedVideo(d) => tagged(serializer, format, None, d),
                    Self::RawAudio(d) => tagged(serializer, format, None, d),
                    Self::CodedAudio(d) => tagged(serializer, format, None, d),
                    Self::SdiAncillary(d) => tagged(serializer, format, Some(MediaType::SdiAncillary), d),
                    $(Self::$json(d) => tagged(serializer, format, Some(MediaType::Json), d),)?
                    Self::Data(d) | Self::Mux(d) => tagged(serializer, format, None, d),
                }
            }
        }

        impl<'de> Deserialize<'de> for FlowDetails {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                fn details<T: DeserializeOwned, E: Error>(attributes: Extensions) -> Result<T, E> {
                    serde_json::from_value(Value::Object(attributes)).map_err(E::custom)
                }

                let mut attributes = Extensions::deserialize(deserializer)?;

                let format = attributes
                    .remove("format")
                    .ok_or_else(|| D::Error::missing_field("format"))?;
                let format: Format = serde_json::from_value(format).map_err(D::Error::custom)?;

                // Removed only if implied by the variant, otherwise it is part of the details.
                let media_type = match attributes.get("media_type") {
                    Some(Value::String(media_type)) => MediaType::from(media_type.as_str()),
                    Some(_) => return Err(D::Error::custom("media_type must be a string")),
                    None => return Err(D::Error::missing_field("media_type")),
                };

                let top_level_type = media_type.as_str().split('/').next();
                match (format, &media_type) {
                    (Format::Video, _) if top_level_type != Some("video") => Err(D::Error::custom(
                        format_args!("invalid media type for a video flow: {media_type}"),
                    )),
                    (Format::Audio, _) if top_level_type != Some("audio") => Err(D::Error::custom(
                        format_args!("invalid media type for an audio flow: {media_type}"),
                    )),
                    (Format::Video, MediaType::VideoRaw) => {
                        attributes.remove("media_type");
                        details(attributes).map(Self::RawVideo)
                    }
                    (Format::Video, _) => details(attributes).map(Self::CodedVideo),
                    (Format::Audio, media_type) if is_linear_pcm(media_type) => {
                        details(attributes).map(Self::RawAudio)
                    }
                    (Format::Audio, _) => details(attributes).map(Self::CodedAudio),
                    (Format::Data, MediaType::SdiAncillary) => {
                        attributes.remove("media_type");
                        details(attributes).map(Self::SdiAncillary)
                    }
                    $((Format::Data, MediaType::Json) => {
                        attributes.remove("media_type");
                        details(attributes).map(Self::$json)
                    })?
                    (Format::Data, _) => details(attributes).map(Self::Data),
                    (Format::Mux, _) => details(attributes).map(Self::Mux),
                }
            }
        }
    };
}
pub(crate) use define_flow;

/// The attributes common to raw and coded video flows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoAttributes {
    /// Width of the picture in pixels
    pub frame_width: u32,
    /// Height of the picture in pixels
    pub frame_height: u32,
    /// Interlace mode, progressive if missing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interlace_mode: Option<InterlaceMode>,
    /// Colorspace
    pub colorspace: Colorspace,
    /// Transfer characteristic, SDR if missing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer_characteristic: Option<TransferCharacteristic>,
}

/// The attributes specific to an uncompressed video flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawVideoFlow {
    /// Attributes common to raw and coded video flows
    #[serde(flatten)]
    pub video: VideoAttributes,
    /// Components of the picture. Must not be empty
    pub components: Vec<VideoComponent>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// A component of an uncompressed video flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoComponent {
    /// Name of the component
    pub name: ComponentName,
    /// Width of the component in pixels
    pub width: u32,
    /// Height of the component in pixels
    pub height: u32,
    /// Number of bits per sample
    pub bit_depth: u32,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The attributes specific to a coded video flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodedVideoFlow {
    /// Media type, must not be `video/raw`
    pub media_type: MediaType,
    /// Attributes common to raw and coded video flows
    #[serde(flatten)]
    pub video: VideoAttributes,
    /// Attributes not defined by the schema, e.g. `profile` and `level`
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The attributes specific to a linear PCM audio flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawAudioFlow {
    /// Media type, must be `audio/L` followed by the bit depth
    pub media_type: MediaType,
    /// Number of samples per second
    pub sample_rate: Rational,
    /// Number of bits per sample
    pub bit_depth: u32,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The attributes specific to a coded audio flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodedAudioFlow {
    /// Media type, must not be `audio/L` followed by a number
    pub media_type: MediaType,
    /// Number of samples per second
    pub sample_rate: Rational,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The attributes specific to an SDI ancillary data flow.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SdiAncillaryFlow {
    /// Types of ancillary data packets contained in the flow
    #[serde(rename = "DID_SDID", default, skip_serializing_if = "Option::is_none")]
    pub did_sdid: Option<Vec<DidSdid>>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Identifies a type of ancillary data packet.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DidSdid {
    /// Data identification word
    #[serde(
        rename = "DID",
        default,
        with = "hex_word",
        skip_serializing_if = "Option::is_none"
    )]
    pub did: Option<u8>,
    /// Secondary data identification word
    #[serde(
        rename = "SDID",
        default,
        with = "hex_word",
        skip_serializing_if = "Option::is_none"
    )]
    pub sdid: Option<u8>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// A flow without any specific attributes other than the media type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenericFlow {
    /// Media type
    pub media_type: MediaType,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Whether a media type matches `audio/L[0-9]+`.
pub(crate) fn is_linear_pcm(media_type: &MediaType) -> bool {
    media_type
        .as_str()
        .strip_prefix("audio/L")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Data identification words are formatted like `0x61`.
mod hex_word {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(word: &Option<u8>, serializer: S) -> Result<S::Ok, S::Error> {
        match word {
            Some(word) => serializer.collect_str(&format_args!("{word:#04x}")),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u8>, D::Error> {
        let word = String::deserialize(deserializer)?;
        word.strip_prefix("0x")
            .filter(|hex| hex.len() == 2 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
            .and_then(|hex| u8::from_str_radix(hex, 16).ok())
            .map(Some)
            .ok_or_else(|| D::Error::custom(format_args!("invalid identification word: {word:?}")))
    }
}

use super::ChannelSymbol;
use crate::common::Extensions;
use serde::{Deserialize, Serialize};

/// Defines `Source` and `SourceDetails` given the type of the details of a data source.
macro_rules! define_source {
    ($data:ty) => {
        use crate::common::{Extensions, Rational, required_nullable};
        use crate::is_04::shared::{AudioSource, ClockName, Format, GenericSource, ResourceCore};
        use serde::{Deserialize, Serialize};
        use uuid::Uuid;

        /// The abstract origin of one or more flows.
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        pub struct Source {
            /// Attributes common to all resources
            #[serde(flatten)]
            pub core: ResourceCore,
            /// Maximum number of grains per second, only applicable to periodic sources
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub grain_rate: Option<Rational>,
            /// Capabilities, not yet defined by the specification
            pub caps: Extensions,
            /// The device which initially created this source
            pub device_id: Uuid,
            /// The sources which came together at the input to this source
            pub parents: Vec<Uuid>,
            /// The clock of the originating node this source is referenced to, if any
            #[serde(deserialize_with = "required_nullable")]
            pub clock_name: Option<ClockName>,
            /// Format specific attributes
            #[serde(flatten)]
            pub details: SourceDetails,
        }

        impl Source {
            /// The format of the source.
            pub fn format(&self) -> Format {
                match self.details {
                    SourceDetails::Video(_) => Format::Video,
                    SourceDetails::Audio(_) => Format::Audio,
                    SourceDetails::Data(_) => Format::Data,
                    SourceDetails::Mux(_) => Format::Mux,
                }
            }

            /// Attributes not defined by the schema.
            pub fn extensions(&self) -> &Extensions {
                match &self.details {
                    SourceDetails::Video(details) | SourceDetails::Mux(details) => {
                        &details.extensions
                    }
                    SourceDetails::Audio(details) => &details.extensions,
                    SourceDetails::Data(details) => &details.extensions,
                }
            }
        }

        /// The format specific attributes of a [`Source`].
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(tag = "format")]
        pub enum SourceDetails {
            /// A video source
            #[serde(rename = "urn:x-nmos:format:video")]
            Video(GenericSource),
            /// An audio source
            #[serde(rename = "urn:x-nmos:format:audio")]
            Audio(AudioSource),
            /// A data source
            #[serde(rename = "urn:x-nmos:format:data")]
            Data($data),
            /// A multiplexed source
            #[serde(rename = "urn:x-nmos:format:mux")]
            Mux(GenericSource),
        }
    };
}
pub(crate) use define_source;

/// A source without any specific attributes.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GenericSource {
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The attributes specific to an audio source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioSource {
    /// Audio channels. Must not be empty
    pub channels: Vec<AudioChannel>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// A channel of an audio source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioChannel {
    /// Freeform label
    pub label: String,
    /// Symbol identifying the role of the channel
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<ChannelSymbol>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

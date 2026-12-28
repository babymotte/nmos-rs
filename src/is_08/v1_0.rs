//! AMWA IS-08 v1.0, see <https://specs.amwa.tv/is-08/v1.0>

mod check;

#[doc(inline)]
pub use crate::common::{Activation, ActivationMode, ErrorResponse};
pub use check::ConstraintError;

use crate::common::{ApiVersion, Extensions, ParseError, TaiTimestamp, present, required_nullable};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::{collections::BTreeMap, fmt, num::NonZeroU32, str::FromStr};
use uuid::Uuid;

/// The API version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 0);

/// The response to `GET /`.
pub const BASE: [&str; 4] = ["inputs/", "outputs/", "map/", "io/"];

/// The response to `GET /inputs/{inputId}`.
pub const INPUT: [&str; 4] = ["properties/", "parent/", "channels/", "caps/"];

/// The response to `GET /outputs/{outputId}`.
pub const OUTPUT: [&str; 4] = ["properties/", "sourceid/", "channels/", "caps/"];

/// The response to `GET /map`.
pub const MAP: [&str; 2] = ["activations/", "active/"];

/// An element of the response to `GET /inputs` and `GET /outputs`.
///
/// Represented by the ID of the input or output followed by a slash.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ResourceListEntry(pub String);

impl fmt::Display for ResourceListEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/", self.0)
    }
}

impl FromStr for ResourceListEntry {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.strip_suffix('/')
            .map(|id| Self(id.to_owned()))
            .ok_or_else(|| ParseError::new("resource list entry", s))
    }
}

impl Serialize for ResourceListEntry {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ResourceListEntry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

/// All inputs and outputs. The response to `GET /io`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Io {
    /// Inputs by ID
    pub inputs: BTreeMap<String, Input>,
    /// Outputs by ID
    pub outputs: BTreeMap<String, Output>,
}

/// An input, i.e. a group of channels which can be routed to outputs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    /// Name and description
    pub properties: Properties,
    /// Where the audio comes from
    pub parent: Parent,
    /// Channels in the order of their index
    pub channels: Vec<Channel>,
    /// Restrictions on how the channels may be routed
    pub caps: InputCaps,
}

/// An output, i.e. a group of channels which the channels of inputs can be routed to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    /// Name and description
    pub properties: Properties,
    /// ID of the IS-04 source constituted by this output, if there is one. This is also the
    /// response to `GET /outputs/{outputId}/sourceid`
    #[serde(deserialize_with = "required_nullable")]
    pub source_id: Option<Uuid>,
    /// Channels in the order of their index
    pub channels: Vec<Channel>,
    /// Restrictions on what may be routed to this output
    pub caps: OutputCaps,
}

/// The response to `GET /inputs/{inputId}/properties` and `GET /outputs/{outputId}/properties`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Properties {
    /// Human readable name
    pub name: String,
    /// Human readable description
    pub description: String,
    /// Attributes which are not part of the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Where the audio of an input comes from. The response to `GET /inputs/{inputId}/parent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(try_from = "RawParent", into = "RawParent")]
pub enum Parent {
    /// Neither an IS-04 source nor a receiver
    #[default]
    None,
    /// The IS-04 source with this ID
    Source(Uuid),
    /// The IS-04 receiver with this ID. Only used if the source is not known
    Receiver(Uuid),
}

/// The JSON representation of [`Parent`].
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawParent {
    #[serde(deserialize_with = "required_nullable")]
    id: Option<Uuid>,
    #[serde(rename = "type", deserialize_with = "required_nullable")]
    parent_type: Option<ParentType>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ParentType {
    Source,
    Receiver,
}

impl TryFrom<RawParent> for Parent {
    type Error = &'static str;

    fn try_from(raw: RawParent) -> Result<Self, Self::Error> {
        match (raw.id, raw.parent_type) {
            (None, None) => Ok(Self::None),
            (Some(id), Some(ParentType::Source)) => Ok(Self::Source(id)),
            (Some(id), Some(ParentType::Receiver)) => Ok(Self::Receiver(id)),
            _ => Err("either both or none of `id` and `type` must be null"),
        }
    }
}

impl From<Parent> for RawParent {
    fn from(parent: Parent) -> Self {
        let (id, parent_type) = match parent {
            Parent::None => (None, None),
            Parent::Source(id) => (Some(id), Some(ParentType::Source)),
            Parent::Receiver(id) => (Some(id), Some(ParentType::Receiver)),
        };
        Self { id, parent_type }
    }
}

/// An element of the response to `GET /inputs/{inputId}/channels` and
/// `GET /outputs/{outputId}/channels`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Channel {
    /// Human readable name
    pub label: String,
    /// Attributes which are not part of the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Restrictions on how the channels of an input may be routed. The response to
/// `GET /inputs/{inputId}/caps`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputCaps {
    /// Whether channels can be reordered. If not, the offset between the indices of input and output
    /// channels must be the same for all channels of this input which are routed to an output
    pub reordering: bool,
    /// Number of consecutive channels which can only be routed together. 1 if there is no such
    /// restriction
    pub block_size: NonZeroU32,
}

/// No restrictions
impl Default for InputCaps {
    fn default() -> Self {
        Self {
            reordering: true,
            block_size: NonZeroU32::MIN,
        }
    }
}

/// Restrictions on what may be routed to an output. The response to `GET /outputs/{outputId}/caps`.
///
/// There are no restrictions by default.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OutputCaps {
    /// IDs of the inputs whose channels can be routed to this output. The list contains `None` if
    /// channels of the output may be unrouted. There are no restrictions if the list itself is
    /// `None`
    #[serde(deserialize_with = "required_nullable")]
    pub routable_inputs: Option<Vec<Option<String>>>,
    /// Attributes which are not part of the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Mapping of channels: output ID → index of the output channel → routed input channel.
pub type MapEntries = BTreeMap<String, BTreeMap<u32, MapEntry>>;

/// What is routed to a channel of an output.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "RawMapEntry", into = "RawMapEntry")]
pub struct MapEntry {
    /// The channel which is routed to the output, `None` if the output channel is unrouted, i.e.
    /// silent
    pub source: Option<InputChannel>,
    /// Attributes which are not part of the schema
    pub extensions: Extensions,
}

impl MapEntry {
    /// Routes the channel of an input.
    pub fn routed(input: impl Into<String>, channel_index: u32) -> Self {
        Self {
            source: Some(InputChannel {
                input: input.into(),
                channel_index,
            }),
            extensions: Extensions::new(),
        }
    }

    /// Doesn't route anything, i.e. the output channel is silent.
    pub fn unrouted() -> Self {
        Self::default()
    }
}

/// A channel of an input. Part of [`MapEntry`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InputChannel {
    /// ID of the input
    pub input: String,
    /// Index of the channel in the input's list of channels
    pub channel_index: u32,
}

/// The JSON representation of [`MapEntry`].
#[derive(Serialize, Deserialize)]
struct RawMapEntry {
    #[serde(deserialize_with = "required_nullable")]
    input: Option<String>,
    #[serde(deserialize_with = "required_nullable")]
    channel_index: Option<u32>,
    #[serde(flatten)]
    extensions: Extensions,
}

impl TryFrom<RawMapEntry> for MapEntry {
    type Error = &'static str;

    fn try_from(raw: RawMapEntry) -> Result<Self, Self::Error> {
        let source = match (raw.input, raw.channel_index) {
            (None, None) => None,
            (Some(input), Some(channel_index)) => Some(InputChannel {
                input,
                channel_index,
            }),
            _ => return Err("either both or none of `input` and `channel_index` must be null"),
        };
        Ok(Self {
            source,
            extensions: raw.extensions,
        })
    }
}

impl From<MapEntry> for RawMapEntry {
    fn from(entry: MapEntry) -> Self {
        let (input, channel_index) = match entry.source {
            Some(source) => (Some(source.input), Some(source.channel_index)),
            None => (None, None),
        };
        Self {
            input,
            channel_index,
            extensions: entry.extensions,
        }
    }
}

/// The current mapping of all outputs. The response to `GET /map/active`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActiveMap {
    /// The last activation that took place. The mapping may have been changed by other means since
    /// then
    pub activation: Activation,
    /// The mapping of all channels of all outputs
    pub map: MapEntries,
}

/// The current mapping of a single output. The response to `GET /map/active/{outputId}`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActiveOutputMap {
    /// The last activation that took place
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub activation: Option<Activation>,
    /// The mapping of all channels of the output, which is the only element of the outer map
    pub map: MapEntries,
}

/// Changes to the mapping. The body of `POST /map/activations`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapActivationRequest {
    /// When to apply the changes
    pub activation: ActivationRequest,
    /// The channels to be changed. All others remain unchanged
    pub action: MapEntries,
    /// Attributes which are not part of the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl MapActivationRequest {
    /// Creates a request without any extensions.
    pub fn new(activation: ActivationRequest, action: MapEntries) -> Self {
        Self {
            activation,
            action,
            extensions: Extensions::new(),
        }
    }
}

/// When to apply the changes of a [`MapActivationRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivationRequest {
    /// Mode of activation
    pub mode: ActivationMode,
    /// Point in time or, if the mode is [`ActivationMode::ScheduledRelative`], a duration. Should be
    /// `None` if the mode is [`ActivationMode::Immediate`]
    #[serde(default)]
    pub requested_time: Option<TaiTimestamp>,
}

impl ActivationRequest {
    /// Applies the changes immediately.
    pub const fn immediate() -> Self {
        Self {
            mode: ActivationMode::Immediate,
            requested_time: None,
        }
    }

    /// Applies the changes at a point in time.
    pub const fn at(time: TaiTimestamp) -> Self {
        Self {
            mode: ActivationMode::ScheduledAbsolute,
            requested_time: Some(time),
        }
    }

    /// Applies the changes after a duration.
    pub const fn after(duration: TaiTimestamp) -> Self {
        Self {
            mode: ActivationMode::ScheduledRelative,
            requested_time: Some(duration),
        }
    }
}

/// Accepted changes to the mapping. The response to `GET /map/activations/{activationId}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapActivation {
    /// When the changes will be or were applied
    pub activation: Activation,
    /// The changed channels
    pub action: MapEntries,
    /// Attributes which are not part of the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Activations by ID.
///
/// The response to `GET /map/activations`, which contains all pending activations, and to
/// `POST /map/activations`, which only contains the one that was requested.
pub type MapActivations = BTreeMap<String, MapActivation>;

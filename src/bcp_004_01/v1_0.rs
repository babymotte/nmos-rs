//! AMWA BCP-004-01 v1.0, see <https://specs.amwa.tv/bcp-004-01/v1.0>

mod compatibility;
mod stream;

pub use compatibility::{Compatibility, Mismatch};
pub use stream::{Evaluation, StreamParameters};

use crate::{
    common::{Extensions, Rational, TaiTimestamp, compare, open_enum, present},
    is_04,
};
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};
use std::{cmp::Ordering, collections::BTreeMap};

const CONSTRAINT_SETS: &str = "constraint_sets";
const VERSION: &str = "version";

/// The attributes which are added to the `caps` of a receiver.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ConstraintSets {
    /// The instant at which any attribute of the `caps` last changed, not only the constraint sets
    pub version: TaiTimestamp,
    /// The receiver accepts streams which satisfy at least one of these. If there are none, no
    /// stream is accepted
    #[serde(rename = "constraint_sets")]
    pub sets: Vec<ConstraintSet>,
}

impl ConstraintSets {
    /// Extracts the constraint sets from the `caps` of a receiver.
    ///
    /// Returns `None` if there is no attribute `constraint_sets`, i.e. if the receiver doesn't
    /// support this specification.
    ///
    /// Prefer the method `constraint_sets` of `ReceiverCaps`, which exists since IS-04 v1.1.
    pub fn from_caps(caps: &Extensions) -> Result<Option<Self>, serde_json::Error> {
        if !caps.contains_key(CONSTRAINT_SETS) {
            return Ok(None);
        }
        let attributes = [CONSTRAINT_SETS, VERSION]
            .into_iter()
            .filter_map(|key| Some((key.to_owned(), caps.get(key)?.clone())));
        serde_json::from_value(Value::Object(attributes.collect())).map(Some)
    }

    /// Adds the constraint sets to the `caps` of a receiver, replacing existing ones.
    ///
    /// Prefer the method `set_constraint_sets` of `ReceiverCaps`, which exists since IS-04 v1.1.
    pub fn insert_into(&self, caps: &mut Extensions) -> Result<(), serde_json::Error> {
        let sets = serde_json::to_value(&self.sets)?;
        caps.insert(CONSTRAINT_SETS.to_owned(), sets);
        caps.insert(VERSION.to_owned(), self.version.to_string().into());
        Ok(())
    }

    /// The enabled constraint sets which are satisfied by a stream, starting with the one the
    /// receiver prefers most.
    ///
    /// If the result is empty, the receiver doesn't accept the stream. See
    /// [`ConstraintSet::evaluate`] on how to find out why, and regarding missing parameters.
    pub fn matching(&self, stream: &StreamParameters) -> Vec<&ConstraintSet> {
        let mut matching: Vec<_> = self
            .sets
            .iter()
            .filter(|set| set.is_enabled() && set.evaluate(stream).is_satisfied())
            .collect();
        matching.sort_by_key(|set| std::cmp::Reverse(set.effective_preference()));
        matching
    }
}

macro_rules! impl_receiver_caps {
    ($($caps:ty),+) => {
        $(
            impl $caps {
                /// The constraint sets according to BCP-004-01.
                ///
                /// Returns `None` if the receiver doesn't support that specification. Fails if the
                /// constraint sets are malformed.
                pub fn constraint_sets(&self) -> Result<Option<ConstraintSets>, serde_json::Error> {
                    ConstraintSets::from_caps(&self.extensions)
                }

                /// Sets the constraint sets according to BCP-004-01 and the version of the
                /// capabilities.
                pub fn set_constraint_sets(
                    &mut self,
                    constraint_sets: &ConstraintSets,
                ) -> Result<(), serde_json::Error> {
                    constraint_sets.insert_into(&mut self.extensions)
                }
            }
        )+
    };
}
// the type in v1.2 is the same as in v1.1
impl_receiver_caps!(is_04::v1_1::ReceiverCaps, is_04::v1_3::ReceiverCaps);

/// Constraints which a stream has to satisfy all at once.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "RawConstraintSet")]
pub struct ConstraintSet {
    /// Human readable name
    #[serde(
        rename = "urn:x-nmos:cap:meta:label",
        skip_serializing_if = "Option::is_none"
    )]
    pub label: Option<String>,
    /// How much the receiver prefers streams satisfying this constraint set over others, from -100
    /// to 100. Defaults to 0 if missing, see [`effective_preference`](Self::effective_preference)
    #[serde(
        rename = "urn:x-nmos:cap:meta:preference",
        skip_serializing_if = "Option::is_none"
    )]
    pub preference: Option<i32>,
    /// Whether the constraint set applies to the current configuration of the receiver. If not, the
    /// receiver has to be reconfigured first by unspecified means. Defaults to `true` if missing,
    /// see [`is_enabled`](Self::is_enabled)
    #[serde(
        rename = "urn:x-nmos:cap:meta:enabled",
        skip_serializing_if = "Option::is_none"
    )]
    pub enabled: Option<bool>,
    /// Constraints by parameter. Must not be empty
    #[serde(flatten)]
    pub constraints: BTreeMap<Parameter, ParameterConstraint>,
    /// Any other attributes, e.g. vendor specific metadata
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl ConstraintSet {
    /// The preference, taking the default into account.
    pub fn effective_preference(&self) -> i32 {
        self.preference.unwrap_or(0)
    }

    /// Whether the constraint set applies to the current configuration of the receiver, taking the
    /// default into account.
    pub fn is_enabled(&self) -> bool {
        self.enabled.unwrap_or(true)
    }
}

/// Which of the flattened attributes are constraints depends on their name, which serde's derive
/// macros don't support.
#[derive(Deserialize)]
struct RawConstraintSet {
    #[serde(
        rename = "urn:x-nmos:cap:meta:label",
        default,
        deserialize_with = "present"
    )]
    label: Option<String>,
    #[serde(
        rename = "urn:x-nmos:cap:meta:preference",
        default,
        deserialize_with = "present"
    )]
    preference: Option<i32>,
    #[serde(
        rename = "urn:x-nmos:cap:meta:enabled",
        default,
        deserialize_with = "present"
    )]
    enabled: Option<bool>,
    #[serde(flatten)]
    attributes: Extensions,
}

impl TryFrom<RawConstraintSet> for ConstraintSet {
    type Error = String;

    fn try_from(raw: RawConstraintSet) -> Result<Self, Self::Error> {
        let mut constraints = BTreeMap::new();
        let mut extensions = Extensions::new();
        for (name, value) in raw.attributes {
            if is_parameter_constraint(&name) {
                let constraint =
                    serde_json::from_value(value).map_err(|e| format!("{name}: {e}"))?;
                constraints.insert(name.into(), constraint);
            } else {
                extensions.insert(name, value);
            }
        }
        Ok(Self {
            label: raw.label,
            preference: raw.preference,
            enabled: raw.enabled,
            constraints,
            extensions,
        })
    }
}

/// Matches `^urn:[a-z0-9][a-z0-9-]{0,30}[a-z0-9]:cap:(?!meta:)`.
fn is_parameter_constraint(name: &str) -> bool {
    let Some((namespace, name)) = name
        .strip_prefix("urn:")
        .and_then(|name| name.split_once(':'))
    else {
        return false;
    };
    let is_alphanumeric = |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    let namespace = namespace.as_bytes();
    (2..=32).contains(&namespace.len())
        && namespace.iter().all(|b| is_alphanumeric(b) || *b == b'-')
        && namespace.first().is_some_and(is_alphanumeric)
        && namespace.last().is_some_and(is_alphanumeric)
        && name
            .strip_prefix("cap:")
            .is_some_and(|name| !name.starts_with("meta:"))
}

open_enum! {
    /// A parameter of a stream which can be constrained, as listed in the
    /// [Capabilities register](https://specs.amwa.tv/nmos-parameter-registers/branches/main/capabilities/).
    #[derive(PartialOrd, Ord)]
    Parameter {
        /// Media type (string):
        MediaType = "urn:x-nmos:cap:format:media_type",
        /// Grain rate (rational):
        GrainRate = "urn:x-nmos:cap:format:grain_rate",
        /// Width of the picture in pixels (integer):
        FrameWidth = "urn:x-nmos:cap:format:frame_width",
        /// Height of the picture in pixels (integer):
        FrameHeight = "urn:x-nmos:cap:format:frame_height",
        /// Interlace mode (string):
        InterlaceMode = "urn:x-nmos:cap:format:interlace_mode",
        /// Colorspace (string):
        Colorspace = "urn:x-nmos:cap:format:colorspace",
        /// Transfer characteristic (string):
        TransferCharacteristic = "urn:x-nmos:cap:format:transfer_characteristic",
        /// Color (sub-)sampling according to SMPTE ST 2110-20, e.g. `YCbCr-4:2:2` (string):
        ColorSampling = "urn:x-nmos:cap:format:color_sampling",
        /// Number of bits per sample of a video component (integer):
        ComponentDepth = "urn:x-nmos:cap:format:component_depth",
        /// Encoding range of the video components (string):
        ComponentRange = "urn:x-nmos:cap:format:component_range",
        /// Bit rate of a compressed flow in kilobits per second (integer):
        FormatBitRate = "urn:x-nmos:cap:format:bit_rate",
        /// Profile, depends on the media type (string):
        Profile = "urn:x-nmos:cap:format:profile",
        /// Level, depends on the media type (string):
        Level = "urn:x-nmos:cap:format:level",
        /// Sublevel, depends on the media type (string):
        Sublevel = "urn:x-nmos:cap:format:sublevel",
        /// Number of audio channels (integer):
        ChannelCount = "urn:x-nmos:cap:format:channel_count",
        /// Number of audio samples per second (rational):
        SampleRate = "urn:x-nmos:cap:format:sample_rate",
        /// Number of bits per audio sample (integer):
        SampleDepth = "urn:x-nmos:cap:format:sample_depth",
        /// IS-07 event type (string):
        EventType = "urn:x-nmos:cap:format:event_type",
        /// Bit rate including the transport overhead in kilobits per second (integer):
        TransportBitRate = "urn:x-nmos:cap:transport:bit_rate",
        /// Duration of the media in a packet in milliseconds (number):
        PacketTime = "urn:x-nmos:cap:transport:packet_time",
        /// Maximum duration of the media in a packet in milliseconds (number):
        MaxPacketTime = "urn:x-nmos:cap:transport:max_packet_time",
        /// Packetization and transmission mode of JPEG XS (string):
        PacketTransmissionMode = "urn:x-nmos:cap:transport:packet_transmission_mode",
        /// Sender type according to SMPTE ST 2110-21 (string):
        St2110_21SenderType = "urn:x-nmos:cap:transport:st2110_21_sender_type",
        /// Whether HDCP encryption and the HKEP protocol are used (boolean):
        Hkep = "urn:x-nmos:cap:transport:hkep",
        /// Whether the Privacy Encryption Protocol is used (boolean):
        Privacy = "urn:x-nmos:cap:transport:privacy",
        /// USB class (integer):
        UsbClass = "urn:x-nmos:cap:transport:usb_class",
    }
}

/// Restricts the value of a parameter. All of the restrictions have to be satisfied.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ParameterConstraint {
    /// Permitted values. Must not be empty if present
    #[serde(
        rename = "enum",
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub enumeration: Option<Vec<ParameterValue>>,
    /// Inclusive minimum, only applicable to numbers and rational numbers
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub minimum: Option<ParameterValue>,
    /// Inclusive maximum, only applicable to numbers and rational numbers
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub maximum: Option<ParameterValue>,
    /// Attributes which are not part of the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl ParameterConstraint {
    /// Only permits certain values.
    pub fn one_of<T: Into<ParameterValue>>(values: impl IntoIterator<Item = T>) -> Self {
        Self {
            enumeration: Some(values.into_iter().map(Into::into).collect()),
            ..Self::default()
        }
    }

    /// Only permits values greater than or equal to a minimum.
    pub fn at_least(minimum: impl Into<ParameterValue>) -> Self {
        Self {
            minimum: Some(minimum.into()),
            ..Self::default()
        }
    }

    /// Only permits values less than or equal to a maximum.
    pub fn at_most(maximum: impl Into<ParameterValue>) -> Self {
        Self {
            maximum: Some(maximum.into()),
            ..Self::default()
        }
    }

    /// Checks whether a value is permitted.
    ///
    /// Returns `None` if this can't be decided, because the type of the value differs from that of
    /// the constraint. Numbers are compared by value, i.e. regardless of their representation.
    ///
    /// There is no special treatment of media types and event types, in contrast to
    /// [`ConstraintSet::evaluate`].
    pub fn permits(&self, value: &ParameterValue) -> Option<bool> {
        self.permits_by(value, ParameterValue::compare)
    }

    fn is_unconstrained(&self) -> bool {
        self.enumeration.is_none() && self.minimum.is_none() && self.maximum.is_none()
    }

    fn permits_by(
        &self,
        value: &ParameterValue,
        compare: impl Fn(&ParameterValue, &ParameterValue) -> Option<Ordering>,
    ) -> Option<bool> {
        let enumeration = self.enumeration.as_ref().map(|permitted| {
            let results: Vec<_> = permitted.iter().map(|p| compare(value, p)).collect();
            if results.contains(&Some(Ordering::Equal)) {
                Some(true)
            } else if results.is_empty() || results.iter().any(Option::is_some) {
                Some(false)
            } else {
                None
            }
        });
        let minimum = self
            .minimum
            .as_ref()
            .map(|m| Some(compare(value, m)?.is_ge()));
        let maximum = self
            .maximum
            .as_ref()
            .map(|m| Some(compare(value, m)?.is_le()));

        let results = [enumeration, minimum, maximum];
        if results.contains(&Some(Some(false))) {
            Some(false)
        } else if results.contains(&Some(None)) {
            None
        } else {
            Some(true)
        }
    }
}

/// The value of a parameter, or a limit of a constraint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ParameterValue {
    /// Boolean
    Boolean(bool),
    /// Integer or floating point number
    Number(Number),
    /// String
    String(String),
    /// Rational number
    Rational(Rational),
}

impl ParameterValue {
    /// Returns `None` if the values are of different types.
    fn compare(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::Boolean(a), Self::Boolean(b)) => Some(a.cmp(b)),
            (Self::Number(a), Self::Number(b)) => compare(a, b),
            (Self::String(a), Self::String(b)) => Some(a.cmp(b)),
            (Self::Rational(a), Self::Rational(b)) => {
                if a.denominator == 0 || b.denominator == 0 {
                    return None;
                }
                let product = |a: u64, b: u64| u128::from(a) * u128::from(b);
                Some(product(a.numerator, b.denominator).cmp(&product(b.numerator, a.denominator)))
            }
            _ => None,
        }
    }

    /// Like [`compare`](Self::compare), but media types are not case sensitive.
    fn compare_media_types(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::String(a), Self::String(b)) => {
                Some(a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase()))
            }
            _ => self.compare(other),
        }
    }
}

macro_rules! impl_from {
    ($($type:ty => $variant:ident),+ $(,)?) => {
        $(
            impl From<$type> for ParameterValue {
                fn from(value: $type) -> Self {
                    Self::$variant(value.into())
                }
            }
        )+
    };
}
impl_from!(
    bool => Boolean,
    i32 => Number,
    u32 => Number,
    i64 => Number,
    u64 => Number,
    Number => Number,
    &str => String,
    String => String,
    Rational => Rational,
);

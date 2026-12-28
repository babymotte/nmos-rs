use super::present;
use crate::common::Extensions;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{DeserializeOwned, Error},
};
use serde_json::Value;
use std::net::IpAddr;

/// The transport parameters of a leg for any transport.
///
/// Values are strings, numbers, booleans or `null`.
pub type TransportParams = Extensions;

/// A transport parameter which can be left to the sender or receiver to decide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AutoOr<T> {
    /// The sender or receiver selects a value, represented by `auto`
    Auto,
    /// A specific value
    Value(T),
}

impl<T> AutoOr<T> {
    /// The specific value, if any.
    pub fn value(self) -> Option<T> {
        match self {
            Self::Auto => None,
            Self::Value(value) => Some(value),
        }
    }
}

impl<T> From<T> for AutoOr<T> {
    fn from(value: T) -> Self {
        Self::Value(value)
    }
}

impl<T: Serialize> Serialize for AutoOr<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Auto => serializer.serialize_str("auto"),
            Self::Value(value) => value.serialize(serializer),
        }
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for AutoOr<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        if value == "auto" {
            Ok(Self::Auto)
        } else {
            serde_json::from_value(value)
                .map(Self::Value)
                .map_err(D::Error::custom)
        }
    }
}

/// Deserializes the parameters which are not defined by the specification itself. Their names have
/// to start with `ext_`.
fn external_params<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Extensions, D::Error> {
    let params = Extensions::deserialize(deserializer)?;
    match params.keys().find(|name| !name.starts_with("ext_")) {
        Some(name) => Err(D::Error::custom(format_args!(
            "unknown transport parameter `{name}`"
        ))),
        None => Ok(params),
    }
}

/// The type of forward error correction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FecType {
    /// XOR
    #[serde(rename = "XOR")]
    Xor,
    /// Reed-Solomon
    #[serde(rename = "Reed-Solomon")]
    ReedSolomon,
}

/// The mode of forward error correction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FecMode {
    /// One dimension
    #[serde(rename = "1D")]
    OneDimensional,
    /// Two dimensions
    #[serde(rename = "2D")]
    TwoDimensional,
}

/// The protocol used for communicating with an MQTT broker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BrokerProtocol {
    /// Without TLS
    #[serde(rename = "mqtt")]
    Mqtt,
    /// With TLS
    #[serde(rename = "secure-mqtt")]
    SecureMqtt,
}

/// The transport parameters of a leg of an RTP sender.
///
/// IP addresses are normalized. If they need to match a string in the constraints literally, use
/// [`TransportParams`] instead.
///
/// All parameters are optional, since `PATCH` requests only contain those to be changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RtpSenderParams {
    /// Address of the interface packets are sent from
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_ip: Option<AutoOr<IpAddr>>,
    /// Address packets are sent to
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub destination_ip: Option<AutoOr<IpAddr>>,
    /// Source port, 5004 by default
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_port: Option<AutoOr<u16>>,
    /// Destination port, 5004 by default
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub destination_port: Option<AutoOr<u16>>,
    /// Whether forward error correction is enabled
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec_enabled: Option<bool>,
    /// Address FEC packets are sent to, same as `destination_ip` by default
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec_destination_ip: Option<AutoOr<IpAddr>>,
    /// Type of forward error correction
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec_type: Option<FecType>,
    /// Mode of forward error correction
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec_mode: Option<FecMode>,
    /// Width of the block over which FEC is calculated in packets, 4 to 200
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec_block_width: Option<u32>,
    /// Height of the block over which FEC is calculated in packets, 4 to 200
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec_block_height: Option<u32>,
    /// Destination port of column FEC packets, `destination_port` + 2 by default
    #[serde(
        default,
        rename = "fec1D_destination_port",
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec1d_destination_port: Option<AutoOr<u16>>,
    /// Destination port of row FEC packets, `destination_port` + 4 by default
    #[serde(
        default,
        rename = "fec2D_destination_port",
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec2d_destination_port: Option<AutoOr<u16>>,
    /// Source port of column FEC packets, `source_port` + 2 by default
    #[serde(
        default,
        rename = "fec1D_source_port",
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec1d_source_port: Option<AutoOr<u16>>,
    /// Source port of row FEC packets, `source_port` + 4 by default
    #[serde(
        default,
        rename = "fec2D_source_port",
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec2d_source_port: Option<AutoOr<u16>>,
    /// Whether RTCP is enabled
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub rtcp_enabled: Option<bool>,
    /// Address RTCP packets are sent to, same as `destination_ip` by default
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub rtcp_destination_ip: Option<AutoOr<IpAddr>>,
    /// Destination port of RTCP packets, `destination_port` + 1 by default
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub rtcp_destination_port: Option<AutoOr<u16>>,
    /// Source port of RTCP packets, `source_port` + 1 by default
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub rtcp_source_port: Option<AutoOr<u16>>,
    /// Whether this leg is active
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub rtp_enabled: Option<bool>,
    /// Parameters defined by other specifications, starting with `ext_`
    #[serde(flatten, deserialize_with = "external_params")]
    pub external: Extensions,
}

/// The transport parameters of a leg of an RTP receiver.
///
/// IP addresses are normalized. If they need to match a string in the constraints literally, use
/// [`TransportParams`] instead.
///
/// All parameters are optional, since `PATCH` requests only contain those to be changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RtpReceiverParams {
    /// Address packets are sent from. In case of multicast this is the source filter, with `null`
    /// meaning any source
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_ip: Option<Option<IpAddr>>,
    /// Multicast group address, `null` in case of unicast
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub multicast_ip: Option<Option<IpAddr>>,
    /// Address of the interface packets are received on
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub interface_ip: Option<AutoOr<IpAddr>>,
    /// Destination port, 5004 by default
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub destination_port: Option<AutoOr<u16>>,
    /// Whether forward error correction is enabled
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec_enabled: Option<bool>,
    /// Address FEC packets are sent to, same as `multicast_ip` or `interface_ip`
    /// by default
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec_destination_ip: Option<AutoOr<IpAddr>>,
    /// Mode of forward error correction, highest number of dimensions by default
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec_mode: Option<AutoOr<FecMode>>,
    /// Destination port of column FEC packets, `destination_port` + 2 by default
    #[serde(
        default,
        rename = "fec1D_destination_port",
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec1d_destination_port: Option<AutoOr<u16>>,
    /// Destination port of row FEC packets, `destination_port` + 4 by default
    #[serde(
        default,
        rename = "fec2D_destination_port",
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub fec2d_destination_port: Option<AutoOr<u16>>,
    /// Whether RTCP is enabled
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub rtcp_enabled: Option<bool>,
    /// Address RTCP packets are sent to, same as `multicast_ip` or `interface_ip`
    /// by default
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub rtcp_destination_ip: Option<AutoOr<IpAddr>>,
    /// Destination port of RTCP packets, `destination_port` + 1 by default
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub rtcp_destination_port: Option<AutoOr<u16>>,
    /// Whether this leg is active
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub rtp_enabled: Option<bool>,
    /// Parameters defined by other specifications, starting with `ext_`
    #[serde(flatten, deserialize_with = "external_params")]
    pub external: Extensions,
}

/// The transport parameters of a leg of an MQTT sender.
///
/// All parameters are optional, since `PATCH` requests only contain those to be changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MqttSenderParams {
    /// Hostname or IP address of the broker, `null` if not configured yet
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub destination_host: Option<Option<AutoOr<String>>>,
    /// Port of the broker
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub destination_port: Option<AutoOr<u16>>,
    /// Protocol used for communicating with the broker
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub broker_protocol: Option<AutoOr<BrokerProtocol>>,
    /// Whether the broker requires authorization
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub broker_authorization: Option<AutoOr<bool>>,
    /// Topic of the messages, `null` if not configured yet
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub broker_topic: Option<Option<String>>,
    /// Topic of status messages, `null` if not configured yet or not used
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub connection_status_broker_topic: Option<Option<String>>,
    /// Parameters defined by other specifications, starting with `ext_`
    #[serde(flatten, deserialize_with = "external_params")]
    pub external: Extensions,
}

/// The transport parameters of a leg of an MQTT receiver.
///
/// All parameters are optional, since `PATCH` requests only contain those to be changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MqttReceiverParams {
    /// Hostname or IP address of the broker, `null` if not configured yet
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_host: Option<Option<AutoOr<String>>>,
    /// Port of the broker
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_port: Option<AutoOr<u16>>,
    /// Protocol used for communicating with the broker
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub broker_protocol: Option<AutoOr<BrokerProtocol>>,
    /// Whether the broker requires authorization
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub broker_authorization: Option<AutoOr<bool>>,
    /// Topic of the messages, `null` if not configured yet
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub broker_topic: Option<Option<String>>,
    /// Topic of status messages, `null` if not configured yet or not used
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub connection_status_broker_topic: Option<Option<String>>,
    /// Parameters defined by other specifications, starting with `ext_`
    #[serde(flatten, deserialize_with = "external_params")]
    pub external: Extensions,
}

/// The transport parameters of a leg of a WebSocket sender.
///
/// All parameters are optional, since `PATCH` requests only contain those to be changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WebSocketSenderParams {
    /// URI of the WebSocket server, `null` if not configured yet
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub connection_uri: Option<Option<AutoOr<String>>>,
    /// Whether the connection requires authorization
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub connection_authorization: Option<AutoOr<bool>>,
    /// Parameters defined by other specifications, starting with `ext_`
    #[serde(flatten, deserialize_with = "external_params")]
    pub external: Extensions,
}

/// The transport parameters of a leg of a WebSocket receiver.
///
/// All parameters are optional, since `PATCH` requests only contain those to be changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WebSocketReceiverParams {
    /// URI of the WebSocket server, `null` if not configured yet
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub connection_uri: Option<Option<String>>,
    /// Whether the connection requires authorization
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub connection_authorization: Option<AutoOr<bool>>,
    /// Parameters defined by other specifications, starting with `ext_`
    #[serde(flatten, deserialize_with = "external_params")]
    pub external: Extensions,
}

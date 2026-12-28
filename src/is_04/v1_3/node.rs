use super::{ClockName, ResourceCore};
use crate::common::{ApiVersion, ClockIdentity, Extensions, MacAddress, required_nullable};
use serde::{Deserialize, Serialize};

/// A logical host which provides devices.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    /// Attributes common to all resources
    #[serde(flatten)]
    pub core: ResourceCore,
    /// HTTP access href for the node's API (deprecated by the specification in favor of `api`)
    pub href: String,
    /// Node hostname (deprecated by the specification)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    /// How to connect to the Node API
    pub api: NodeApi,
    /// Capabilities, not yet defined by the specification
    pub caps: Extensions,
    /// Services running on the node
    pub services: Vec<Service>,
    /// Clocks available to devices of this node
    pub clocks: Vec<Clock>,
    /// Network interfaces available to devices of this node
    pub interfaces: Vec<Interface>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// How to connect to a Node API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeApi {
    /// Supported versions of the Node API
    pub versions: Vec<ApiVersion>,
    /// Endpoints at which the Node API is available
    pub endpoints: Vec<Endpoint>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// An endpoint at which a Node API is available.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Endpoint {
    /// IP address or hostname
    pub host: String,
    /// Port number
    pub port: u16,
    /// Protocol
    pub protocol: Protocol,
    /// Whether the endpoint requires authorization, `false` if missing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization: Option<bool>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The protocol of an [`Endpoint`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    /// HTTP
    Http,
    /// HTTPS
    Https,
}

/// A service running on a node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Service {
    /// URL of the service
    pub href: String,
    /// URN identifying the type of service
    #[serde(rename = "type")]
    pub service_type: String,
    /// Whether the service requires authorization, `false` if missing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization: Option<bool>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// A clock provided by a node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ref_type", rename_all = "lowercase")]
pub enum Clock {
    /// A clock without external reference
    Internal(InternalClock),
    /// A clock referenced to PTP
    Ptp(PtpClock),
}

impl Clock {
    /// The name of the clock.
    pub fn name(&self) -> &ClockName {
        match self {
            Self::Internal(clock) => &clock.name,
            Self::Ptp(clock) => &clock.name,
        }
    }
}

/// A clock without external reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InternalClock {
    /// Name of the clock, unique within the node
    pub name: ClockName,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// A clock referenced to PTP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtpClock {
    /// Name of the clock, unique within the node
    pub name: ClockName,
    /// Whether the reference is synchronized to TAI
    pub traceable: bool,
    /// Version of PTP
    pub version: PtpVersion,
    /// Identity of the grandmaster
    pub gmid: ClockIdentity,
    /// Whether the clock is locked to the reference
    pub locked: bool,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The version of PTP used by a [`PtpClock`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PtpVersion {
    /// PTPv2, the only version permitted by the specification
    #[serde(rename = "IEEE1588-2008")]
    Ieee1588_2008,
}

/// A network interface of a node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Interface {
    /// Name of the interface, referred to by senders and receivers in their `interface_bindings`
    pub name: String,
    /// Chassis ID as signalled via LLDP, `None` if unavailable
    #[serde(deserialize_with = "required_nullable")]
    pub chassis_id: Option<LldpId>,
    /// Port ID as signalled via LLDP or ARP
    pub port_id: MacAddress,
    /// The network device (i.e. switch) this interface is connected to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attached_network_device: Option<AttachedNetworkDevice>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The network device an [`Interface`] is connected to, as signalled via LLDP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachedNetworkDevice {
    /// Chassis ID
    pub chassis_id: LldpId,
    /// Port ID
    pub port_id: LldpId,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// A chassis or port ID as signalled via LLDP.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LldpId {
    /// A MAC address
    Mac(MacAddress),
    /// Anything else
    Other(String),
}

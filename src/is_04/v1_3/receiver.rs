use super::{Format, MediaType, ResourceCore, Transport};
use crate::common::{Extensions, required_nullable};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Receives a flow from the network.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receiver {
    /// Attributes common to all resources
    #[serde(flatten)]
    pub core: ResourceCore,
    /// The device this receiver belongs to
    pub device_id: Uuid,
    /// Transport accepted by the receiver
    pub transport: Transport,
    /// Names of the node's interfaces used by this receiver
    pub interface_bindings: Vec<String>,
    /// How the receiver is currently configured to receive data
    pub subscription: ReceiverSubscription,
    /// Format of the flows accepted by the receiver
    pub format: Format,
    /// Capabilities of the receiver
    pub caps: ReceiverCaps,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// How a receiver is currently configured to receive data.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReceiverSubscription {
    /// The sender data is received from. Only set if the receiver is active and receiving from an
    /// NMOS sender
    #[serde(deserialize_with = "required_nullable")]
    pub sender_id: Option<Uuid>,
    /// Whether the receiver is enabled and configured to receive data
    pub active: bool,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The capabilities of a receiver.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReceiverCaps {
    /// Media types accepted by the receiver. Must not be empty if present
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_types: Option<Vec<MediaType>>,
    /// IS-07 event types accepted by the receiver, only applicable to [`Format::Data`]. Must not be
    /// empty if present
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_types: Option<Vec<String>>,
    /// Attributes not defined by the schema, e.g. the `constraint_sets` of BCP-004-01
    #[serde(flatten)]
    pub extensions: Extensions,
}

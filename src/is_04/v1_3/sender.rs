use super::{ResourceCore, Transport};
use crate::common::{Extensions, required_nullable};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Sends a flow to the network.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sender {
    /// Attributes common to all resources
    #[serde(flatten)]
    pub core: ResourceCore,
    /// Capabilities of the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caps: Option<Extensions>,
    /// The flow currently passing through this sender, if any
    #[serde(deserialize_with = "required_nullable")]
    pub flow_id: Option<Uuid>,
    /// Transport used by the sender
    pub transport: Transport,
    /// The device this sender belongs to
    pub device_id: Uuid,
    /// URL of a file describing how to connect to the sender (e.g. an SDP file), `None` if the
    /// transport doesn't require one
    #[serde(deserialize_with = "required_nullable")]
    pub manifest_href: Option<String>,
    /// Names of the node's interfaces used by this sender
    pub interface_bindings: Vec<String>,
    /// How the sender is currently configured to send data
    pub subscription: SenderSubscription,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// How a sender is currently configured to send data.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SenderSubscription {
    /// The receiver data is sent to. Only set if the sender is active, uses a unicast push-based
    /// transport and is sending to an NMOS receiver
    #[serde(deserialize_with = "required_nullable")]
    pub receiver_id: Option<Uuid>,
    /// Whether the sender is enabled and configured to send data
    pub active: bool,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

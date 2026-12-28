use super::{ControlType, DeviceType, ResourceCore};
use crate::common::Extensions;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A functional block of a node which provides senders, receivers, sources and flows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    /// Attributes common to all resources
    #[serde(flatten)]
    pub core: ResourceCore,
    /// Type of the device
    #[serde(rename = "type")]
    pub device_type: DeviceType,
    /// The node which provides this device
    pub node_id: Uuid,
    /// Senders of this device (deprecated by the specification)
    pub senders: Vec<Uuid>,
    /// Receivers of this device (deprecated by the specification)
    pub receivers: Vec<Uuid>,
    /// Control endpoints exposed for this device
    pub controls: Vec<Control>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// A control endpoint of a device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Control {
    /// URL of the endpoint, not necessarily HTTP
    pub href: String,
    /// Type of the endpoint
    #[serde(rename = "type")]
    pub control_type: ControlType,
    /// Whether the endpoint requires authorization, `false` if missing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization: Option<bool>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

//! Types which are identical in several versions prior to v1.3, but differ from those in v1.3.

use super::{ControlType, DeviceType, MediaType, Protocol, ResourceCore, ResourcePath};
use crate::common::{ApiVersion, Extensions};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use flow::*;
pub use source::*;

mod flow {
    crate::is_04::shared::define_flow!();
}

mod source {
    crate::is_04::shared::define_source!(GenericSource);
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
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// A service running on a node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Service {
    /// URL of the service
    pub href: String,
    /// URN identifying the type of service
    #[serde(rename = "type")]
    pub service_type: String,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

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
    /// Senders of this device (deprecated by the specification since v1.2)
    pub senders: Vec<Uuid>,
    /// Receivers of this device (deprecated by the specification since v1.2)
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
    /// Attributes not defined by the schema, e.g. the `constraint_sets` of BCP-004-01
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The body of `POST /subscriptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionRequest {
    /// Minimum interval between consecutive WebSocket messages in milliseconds
    pub max_update_rate_ms: u64,
    /// Whether to retain the subscription after the last client disconnected
    pub persist: bool,
    /// Whether a secure WebSocket connection is required. If missing, this depends on whether the
    /// Query API is accessed via HTTPS
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secure: Option<bool>,
    /// The type of resources to subscribe to
    pub resource_path: ResourcePath,
    /// Query parameters to filter the resources by
    pub params: Extensions,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// A subscription, as returned by `/subscriptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subscription {
    /// Globally unique identifier
    pub id: Uuid,
    /// URL of the WebSocket to connect to
    pub ws_href: String,
    /// Minimum interval between consecutive WebSocket messages in milliseconds
    pub max_update_rate_ms: u64,
    /// Whether the subscription is retained after the last client disconnected
    pub persist: bool,
    /// Whether a secure WebSocket connection is required
    pub secure: bool,
    /// The type of resources subscribed to
    pub resource_path: ResourcePath,
    /// Query parameters the resources are filtered by
    pub params: Extensions,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

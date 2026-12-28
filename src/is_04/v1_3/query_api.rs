//! Requests and responses specific to the Query API.

use super::Resource;
use crate::common::{Extensions, Rational, TaiTimestamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The response to `GET /`.
pub const BASE: [&str; 7] = [
    "nodes/",
    "sources/",
    "flows/",
    "devices/",
    "senders/",
    "receivers/",
    "subscriptions/",
];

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
    /// Whether the WebSocket connection requires authorization. If missing, this depends on whether
    /// the Query API requires authorization
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization: Option<bool>,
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
    /// Whether the WebSocket connection requires authorization
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization: Option<bool>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The type of resources a subscription relates to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
pub enum ResourcePath {
    #[serde(rename = "/nodes")]
    Nodes,
    #[serde(rename = "/devices")]
    Devices,
    #[serde(rename = "/sources")]
    Sources,
    #[serde(rename = "/flows")]
    Flows,
    #[serde(rename = "/senders")]
    Senders,
    #[serde(rename = "/receivers")]
    Receivers,
}

/// A message sent by the Query API via WebSocket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataGrain {
    /// Type of the grain
    pub grain_type: GrainType,
    /// ID of the Query API instance
    pub source_id: Uuid,
    /// ID of the subscription
    pub flow_id: Uuid,
    /// Time at which the payload was generated
    pub origin_timestamp: TaiTimestamp,
    /// Time at which the payload was generated
    pub sync_timestamp: TaiTimestamp,
    /// Time at which the metadata was generated
    pub creation_timestamp: TaiTimestamp,
    /// Not meaningful for the Query API, may be ignored
    pub rate: Rational,
    /// Not meaningful for the Query API, may be ignored
    pub duration: Rational,
    /// Payload
    pub grain: GrainPayload,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The type of a [`DataGrain`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GrainType {
    /// An event
    Event,
}

/// The payload of a [`DataGrain`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrainPayload {
    /// Type of the payload
    #[serde(rename = "type")]
    pub payload_type: PayloadType,
    /// The type of resources subscribed to
    pub topic: Topic,
    /// Changes which have occurred. Must not be empty
    pub data: Vec<ResourceChange>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The type of a [`GrainPayload`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PayloadType {
    /// Event data
    #[serde(rename = "urn:x-nmos:format:data.event")]
    DataEvent,
}

/// The type of resources a [`GrainPayload`] relates to.
///
/// Same as [`ResourcePath`] but with a trailing slash in the JSON representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
pub enum Topic {
    #[serde(rename = "/nodes/")]
    Nodes,
    #[serde(rename = "/devices/")]
    Devices,
    #[serde(rename = "/sources/")]
    Sources,
    #[serde(rename = "/flows/")]
    Flows,
    #[serde(rename = "/senders/")]
    Senders,
    #[serde(rename = "/receivers/")]
    Receivers,
}

/// A change of a resource.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceChange {
    /// ID of the resource
    pub path: Uuid,
    /// The resource before the change, `None` if it didn't exist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre: Option<Resource>,
    /// The resource after the change, `None` if it no longer exists
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post: Option<Resource>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

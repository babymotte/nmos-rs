//! AMWA IS-04 v1.0, see <https://specs.amwa.tv/is-04/v1.0>
//!
//! This version differs considerably from the later ones. Most notably, sources and flows don't have
//! any attributes specific to their format, and not all resources have a description and tags.

pub mod node_api {
    //! Requests and responses specific to the Node API.

    crate::is_04::shared::node_api::define_node_api!();
}

pub mod registration_api {
    //! Requests and responses specific to the Registration API.

    crate::is_04::shared::registration_api::define_registration_api!();
}

pub mod query_api {
    //! Requests and responses specific to the Query API.

    crate::is_04::shared::query_api::define_data_grain!();

    /// The body of `POST /subscriptions`.
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct SubscriptionRequest {
        /// Minimum interval between consecutive WebSocket messages in milliseconds
        pub max_update_rate_ms: u64,
        /// Whether to retain the subscription after the last client disconnected
        pub persist: bool,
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
        /// The type of resources subscribed to
        pub resource_path: ResourcePath,
        /// Query parameters the resources are filtered by
        pub params: Extensions,
        /// Attributes not defined by the schema
        #[serde(flatten)]
        pub extensions: Extensions,
    }
}

mod resource {
    crate::is_04::shared::define_resource!();
}

pub use super::shared::{DeviceType, Format, before_v1_3::Service};
#[doc(inline)]
pub use crate::common::{ErrorResponse, Transport};
pub use resource::*;

use crate::common::{ApiVersion, Extensions, Tags, TaiTimestamp, required_nullable};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The API version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 0);

/// The attributes common to all resources.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceCore {
    /// Globally unique identifier
    pub id: Uuid,
    /// The instant at which an attribute of the resource last changed
    pub version: TaiTimestamp,
    /// Freeform label
    pub label: String,
}

/// A logical host which provides devices.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    /// Attributes common to all resources
    #[serde(flatten)]
    pub core: ResourceCore,
    /// HTTP access href for the node's API
    pub href: String,
    /// Node hostname
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    /// Capabilities, not yet defined by the specification
    pub caps: Extensions,
    /// Services running on the node
    pub services: Vec<Service>,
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
    /// Senders of this device
    pub senders: Vec<Uuid>,
    /// Receivers of this device
    pub receivers: Vec<Uuid>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The abstract origin of one or more flows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// Attributes common to all resources
    #[serde(flatten)]
    pub core: ResourceCore,
    /// Detailed description
    pub description: String,
    /// Freeform tags
    pub tags: Tags,
    /// Format of the source. [`Format::Mux`] is not permitted by this version of the specification
    /// and only occurs in resources which a Query API translated from a later version
    pub format: Format,
    /// Capabilities, not yet defined by the specification
    pub caps: Extensions,
    /// The device which initially created this source
    pub device_id: Uuid,
    /// The sources which came together at the input to this source
    pub parents: Vec<Uuid>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// A concrete representation of the content emanating from a source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flow {
    /// Attributes common to all resources
    #[serde(flatten)]
    pub core: ResourceCore,
    /// Detailed description
    pub description: String,
    /// Freeform tags
    pub tags: Tags,
    /// Format of the flow. [`Format::Mux`] is not permitted by this version of the specification
    /// and only occurs in resources which a Query API translated from a later version
    pub format: Format,
    /// The source which initially created this flow
    pub source_id: Uuid,
    /// The flows which came together to generate this flow
    pub parents: Vec<Uuid>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Sends a flow to the network.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sender {
    /// Attributes common to all resources
    #[serde(flatten)]
    pub core: ResourceCore,
    /// Detailed description
    pub description: String,
    /// Freeform tags
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Tags>,
    /// The flow currently passing through this sender.
    ///
    /// This version of the specification requires a flow. `None` only occurs in resources which a
    /// Query API translated from a later version
    #[serde(deserialize_with = "required_nullable")]
    pub flow_id: Option<Uuid>,
    /// Transport used by the sender
    pub transport: Transport,
    /// The device this sender belongs to
    pub device_id: Uuid,
    /// URL of a file describing how to connect to the sender (e.g. an SDP file).
    ///
    /// This version of the specification requires a URL. `None` only occurs in resources which a
    /// Query API translated from v1.3
    #[serde(deserialize_with = "required_nullable")]
    pub manifest_href: Option<String>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Receives a flow from the network.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receiver {
    /// Attributes common to all resources
    #[serde(flatten)]
    pub core: ResourceCore,
    /// Detailed description
    pub description: String,
    /// Freeform tags
    pub tags: Tags,
    /// The device this receiver belongs to
    pub device_id: Uuid,
    /// Transport accepted by the receiver
    pub transport: Transport,
    /// How the receiver is currently configured to receive data
    pub subscription: ReceiverSubscription,
    /// Format of the flows accepted by the receiver
    pub format: Format,
    /// Capabilities, not yet defined by the specification
    pub caps: Extensions,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// How a receiver is currently configured to receive data.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReceiverSubscription {
    /// The sender the receiver is subscribed to, if any
    #[serde(default)]
    pub sender_id: Option<Uuid>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

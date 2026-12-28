use serde::{Deserialize, Serialize};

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

/// The type of a `DataGrain`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GrainType {
    /// An event
    Event,
}

/// The type of a `GrainPayload`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PayloadType {
    /// Event data
    #[serde(rename = "urn:x-nmos:format:data.event")]
    DataEvent,
}

/// The type of resources a `GrainPayload` relates to.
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

/// Defines the messages sent via WebSocket in terms of the resources of the respective version.
macro_rules! define_data_grain {
    () => {
        pub use crate::is_04::shared::query_api::{
            BASE, GrainType, PayloadType, ResourcePath, Topic,
        };

        use super::Resource;
        use crate::common::{Extensions, Rational, TaiTimestamp};
        use serde::{Deserialize, Serialize};
        use uuid::Uuid;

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

        /// The payload of a `DataGrain`.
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
    };
}
pub(crate) use define_data_grain;

//! AMWA IS-04 v1.1, see <https://specs.amwa.tv/is-04/v1.1>
//!
//! Compared to [v1.2](super::v1_2), nodes don't list their network interfaces, and senders don't
//! have a subscription.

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

    pub use crate::is_04::shared::before_v1_3::{Subscription, SubscriptionRequest};
}

mod resource {
    crate::is_04::shared::define_resource!();
}

pub use super::shared::{
    AudioChannel, AudioSource, ChannelSymbol, Clock, ClockName, CodedAudioFlow, CodedVideoFlow,
    Colorspace, ComponentName, ControlType, DeviceType, DidSdid, Format, GenericFlow,
    GenericSource, InterlaceMode, InternalClock, InvalidClockName, MediaType, Protocol, PtpClock,
    PtpVersion, RawAudioFlow, RawVideoFlow, ResourceCore, SdiAncillaryFlow, TransferCharacteristic,
    VideoAttributes, VideoComponent,
    before_v1_3::{
        Control, Device, Endpoint, Flow, FlowDetails, NodeApi, ReceiverCaps, Service, Source,
        SourceDetails,
    },
};
#[doc(inline)]
pub use crate::common::{ErrorResponse, Transport};
pub use resource::*;

use crate::common::{ApiVersion, Extensions, required_nullable};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The API version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 1);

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
    /// The flow currently passing through this sender, if any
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
    /// The device this receiver belongs to
    pub device_id: Uuid,
    /// Transport accepted by the receiver
    pub transport: Transport,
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
    /// The sender the receiver is subscribed to, if any
    #[serde(deserialize_with = "required_nullable")]
    pub sender_id: Option<Uuid>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

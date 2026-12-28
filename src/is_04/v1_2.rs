//! AMWA IS-04 v1.2, see <https://specs.amwa.tv/is-04/v1.2>
//!
//! Compared to [v1.3](super::v1_3), endpoints don't signal whether they require authorization, and
//! there are no IS-07 event types.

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
    GenericSource, InterlaceMode, InternalClock, InvalidClockName, LldpId, MediaType, Protocol,
    PtpClock, PtpVersion, RawAudioFlow, RawVideoFlow, ReceiverSubscription, ResourceCore,
    SdiAncillaryFlow, SenderSubscription, TransferCharacteristic, VideoAttributes, VideoComponent,
    before_v1_3::{
        Control, Device, Endpoint, Flow, FlowDetails, NodeApi, ReceiverCaps, Service, Source,
        SourceDetails,
    },
};
#[doc(inline)]
pub use crate::common::{ErrorResponse, Transport};
pub use resource::*;

use crate::common::{ApiVersion, Extensions, MacAddress, required_nullable};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The API version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 2);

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
    /// URL of a file describing how to connect to the sender (e.g. an SDP file).
    ///
    /// This version of the specification requires a URL. `None` only occurs in resources which a
    /// Query API translated from v1.3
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

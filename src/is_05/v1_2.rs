//! AMWA IS-05 v1.2, see <https://specs.amwa.tv/is-05/v1.2>
//!
//! Compared to [v1.1](super::v1_1), transports other than RTP, MQTT and WebSocket are permitted. Use
//! [`TransportParams`] for those.
//!
//! The response of the `/transporttype` endpoint is a [`Transport`] without any subclassification.

pub use super::shared::{
    ActivationRequest, AutoOr, BASE, BULK, BrokerProtocol, BulkRequestItem, BulkResponseItem,
    Constraint, Constraints, FecMode, FecType, MqttReceiverParams, MqttSenderParams, RECEIVER,
    Receiver, ReceiverPatch, ResourceListEntry, RtpReceiverParams, RtpSenderParams, SENDER, SINGLE,
    Sender, SenderPatch, TransportFile, TransportParams, WebSocketReceiverParams,
    WebSocketSenderParams,
};
#[cfg(feature = "constraint-check")]
pub use super::shared::{ConstraintError, Violation};
#[doc(inline)]
pub use crate::common::{Activation, ActivationMode, ErrorResponse, Transport};

use crate::common::ApiVersion;

/// The API version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 2);

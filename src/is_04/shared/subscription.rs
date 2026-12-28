use crate::common::{Extensions, required_nullable};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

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

//! Requests and responses specific to the Node API.

use super::Sender;
use crate::common::Extensions;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error, ser::SerializeMap};
use serde_json::Value;

/// The response to `GET /`.
pub const BASE: [&str; 6] = [
    "self/",
    "sources/",
    "flows/",
    "devices/",
    "senders/",
    "receivers/",
];

/// The body of `PUT /receivers/{receiverId}/target` (deprecated by the specification in favor of
/// IS-05).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReceiverTarget {
    /// Subscribe to a sender
    Sender(Box<Sender>),
    /// Unsubscribe, represented by an empty object
    None,
}

impl Serialize for ReceiverTarget {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Sender(sender) => sender.serialize(serializer),
            Self::None => serializer.serialize_map(Some(0))?.end(),
        }
    }
}

impl<'de> Deserialize<'de> for ReceiverTarget {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let attributes = Extensions::deserialize(deserializer)?;
        if attributes.is_empty() {
            Ok(Self::None)
        } else {
            serde_json::from_value(Value::Object(attributes))
                .map(Self::Sender)
                .map_err(D::Error::custom)
        }
    }
}

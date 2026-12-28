use crate::common::ParseError;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::{fmt, str::FromStr};
use uuid::Uuid;

/// The response to `GET /`.
pub const BASE: [&str; 2] = ["bulk/", "single/"];

/// The response to `GET /bulk`.
pub const BULK: [&str; 2] = ["senders/", "receivers/"];

/// The response to `GET /single`.
pub const SINGLE: [&str; 2] = ["senders/", "receivers/"];

/// The response to `GET /single/senders/{senderId}` since v1.1.
pub const SENDER: [&str; 5] = [
    "constraints/",
    "staged/",
    "active/",
    "transportfile/",
    "transporttype/",
];

/// The response to `GET /single/receivers/{receiverId}` since v1.1.
pub const RECEIVER: [&str; 4] = ["constraints/", "staged/", "active/", "transporttype/"];

/// An element of the response to `GET /single/senders` and `GET /single/receivers`.
///
/// Represented by the ID of the sender or receiver followed by a slash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ResourceListEntry(pub Uuid);

impl fmt::Display for ResourceListEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/", self.0)
    }
}

impl FromStr for ResourceListEntry {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.strip_suffix('/')
            .and_then(|id| id.parse().ok())
            .map(Self)
            .ok_or_else(|| ParseError::new("resource list entry", s))
    }
}

impl Serialize for ResourceListEntry {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ResourceListEntry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

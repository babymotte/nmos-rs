use crate::common::Extensions;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// An element of the body of `POST /bulk/senders` and `POST /bulk/receivers`.
///
/// `T` is the `PATCH` request for a single sender or receiver.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BulkRequestItem<T> {
    /// ID of the sender or receiver
    pub id: Uuid,
    /// Request to apply
    pub params: T,
}

/// An element of the response to `POST /bulk/senders` and `POST /bulk/receivers`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkResponseItem {
    /// ID of the sender or receiver
    pub id: Uuid,
    /// HTTP status code which an individual request would have resulted in
    pub code: u16,
    /// Human readable message suitable for being displayed to the user, only in case of an error
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Information which may help a programmer working with the API, only in case of an error
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub debug: Option<String>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

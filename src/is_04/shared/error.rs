use serde::{Deserialize, Serialize};

/// The body of all responses with an HTTP status code of 400 and above.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorResponse {
    /// HTTP status code
    pub code: u16,
    /// Human readable message suitable for being displayed to the user
    pub error: String,
    /// Information which may help a programmer working with the API
    #[serde(deserialize_with = "crate::common::required_nullable")]
    pub debug: Option<String>,
}

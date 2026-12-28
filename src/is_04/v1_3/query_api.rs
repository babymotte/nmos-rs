//! Requests and responses specific to the Query API.

crate::is_04::shared::query_api::define_data_grain!();

/// The body of `POST /subscriptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionRequest {
    /// Minimum interval between consecutive WebSocket messages in milliseconds
    pub max_update_rate_ms: u64,
    /// Whether to retain the subscription after the last client disconnected
    pub persist: bool,
    /// Whether a secure WebSocket connection is required. If missing, this depends on whether the
    /// Query API is accessed via HTTPS
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secure: Option<bool>,
    /// The type of resources to subscribe to
    pub resource_path: ResourcePath,
    /// Query parameters to filter the resources by
    pub params: Extensions,
    /// Whether the WebSocket connection requires authorization. If missing, this depends on whether
    /// the Query API requires authorization
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization: Option<bool>,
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
    /// Whether a secure WebSocket connection is required
    pub secure: bool,
    /// The type of resources subscribed to
    pub resource_path: ResourcePath,
    /// Query parameters the resources are filtered by
    pub params: Extensions,
    /// Whether the WebSocket connection requires authorization
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization: Option<bool>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

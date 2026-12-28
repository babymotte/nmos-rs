//! AMWA IS-04 v1.3, see <https://specs.amwa.tv/is-04/v1.3>
//!
//! * [`Node`], [`Device`], [`Source`], [`Flow`], [`Sender`], [`Receiver`] are the resources that
//!   make up the data model. [`Resource`] is any one of them.
//! * [`node_api`], [`registration_api`] and [`query_api`] contain the requests and responses which
//!   are specific to the respective API.
//!
//! # Leniency
//!
//! Attributes required by the JSON schemas must be present. The following constraints are *not*
//! enforced:
//!
//! * UUIDs are not checked for their version and variant
//! * URIs and hostnames are plain strings
//! * lists may be empty where the schema demands at least one element
//! * the media types in [`ReceiverCaps`] are not checked against the receiver's format

pub mod node_api;
pub mod query_api;
pub mod registration_api;

mod device;
mod flow;
mod node;
mod receiver;
mod resource;
mod sender;
mod source;
mod values;

pub use device::*;
pub use flow::*;
pub use node::*;
pub use receiver::*;
pub use resource::*;
pub use sender::*;
pub use source::*;
pub use values::*;

use crate::common::ApiVersion;
use serde::{Deserialize, Serialize};

/// The API version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 3);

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

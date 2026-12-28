//! AMWA IS-05 v1.0, see <https://specs.amwa.tv/is-05/v1.0>
//!
//! The only transport with parameters is RTP. In contrast to the schemas of this version,
//! [`RtpSenderParams`] and [`RtpReceiverParams`] reject unknown parameters unless their name starts
//! with `ext_`, as in later versions. Use [`TransportParams`] if this is an issue.

pub use super::shared::{
    Activation, ActivationMode, ActivationRequest, AutoOr, BASE, BULK, BulkRequestItem,
    BulkResponseItem, Constraint, Constraints, FecMode, FecType, Receiver, ResourceListEntry,
    RtpReceiverParams, RtpSenderParams, SINGLE, Sender, SenderPatch, TransportFile,
    TransportParams,
};
#[cfg(feature = "constraint-check")]
pub use super::shared::{ConstraintError, Violation};
#[doc(inline)]
pub use crate::common::ErrorResponse;

use super::shared::{convert, present};
use crate::common::ApiVersion;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

/// The API version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 0);

/// The response to `GET /single/senders/{senderId}`.
pub const SENDER: [&str; 4] = ["constraints/", "staged/", "active/", "transportfile/"];

/// The response to `GET /single/receivers/{receiverId}`.
pub const RECEIVER: [&str; 3] = ["constraints/", "staged/", "active/"];

/// The body of `PATCH /single/receivers/{receiverId}/staged`.
///
/// Missing attributes remain unchanged. See the [module documentation](crate::is_05) regarding the
/// type of the transport parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, bound(deserialize = "P: Deserialize<'de>"))]
pub struct ReceiverPatch<P = TransportParams> {
    /// The sender data is received from, `None` unless it is an NMOS sender
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub sender_id: Option<Option<Uuid>>,
    /// Whether the receiver is enabled
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub master_enable: Option<bool>,
    /// Whether and when to activate the staged parameters
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub activation: Option<ActivationRequest>,
    /// Transport file, e.g. an SDP file
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub transport_file: Option<TransportFilePatch>,
    /// Parameters of each leg. The number of legs must match the constraints. A leg which doesn't
    /// change has to be included without any parameters
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub transport_params: Option<Vec<P>>,
}

// not derived, since that would require `P: Default`
impl<P> Default for ReceiverPatch<P> {
    fn default() -> Self {
        Self {
            sender_id: None,
            master_enable: None,
            activation: None,
            transport_file: None,
            transport_params: None,
        }
    }
}

impl<P: Serialize> ReceiverPatch<P> {
    /// Converts the transport parameters to a different type.
    ///
    /// Fails if the parameters are not supported by that type.
    pub fn convert_params<Q: DeserializeOwned>(
        self,
    ) -> Result<ReceiverPatch<Q>, serde_json::Error> {
        Ok(ReceiverPatch {
            transport_params: match &self.transport_params {
                Some(params) => Some(convert(params)?),
                None => None,
            },
            sender_id: self.sender_id,
            master_enable: self.master_enable,
            activation: self.activation,
            transport_file: self.transport_file,
        })
    }
}

/// The changes to a [`TransportFile`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransportFilePatch {
    /// Content of the file
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub data: Option<Option<String>>,
    /// Media type of the file, e.g. `application/sdp`
    #[serde(
        default,
        rename = "type",
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub media_type: Option<Option<String>>,
}

#[cfg(feature = "constraint-check")]
impl<P: Serialize> ReceiverPatch<P> {
    /// Checks whether the transport parameters satisfy the constraints of the receiver, as returned
    /// by its `/constraints` endpoint.
    ///
    /// Returns the first problem found. In addition to the constraints on the values, the number
    /// of legs has to match and all parameters have to be listed in the constraints. `auto` is
    /// always accepted, except for parameters which don't support it according to the
    /// specification.
    ///
    /// This does not check whether untyped parameters conform to the specification itself. Use
    /// `convert_params` for that.
    pub fn check_constraints(
        &self,
        constraints: &[std::collections::BTreeMap<String, Constraint>],
    ) -> Result<(), ConstraintError> {
        super::shared::check_receiver_params(self.transport_params.as_deref(), constraints)
    }
}

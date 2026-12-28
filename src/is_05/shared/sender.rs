use super::{ActivationRequest, TransportParams, convert, present};
use crate::common::{Activation, required_nullable};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

/// The staged or active parameters of a sender.
///
/// See the [module documentation](crate::is_05) regarding the type of the transport parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sender<P = TransportParams> {
    /// The receiver data is sent to, `None` unless it is an NMOS receiver and the transport is unicast
    #[serde(deserialize_with = "required_nullable")]
    pub receiver_id: Option<Uuid>,
    /// Whether the sender is enabled
    pub master_enable: bool,
    /// State of the activation
    pub activation: Activation,
    /// Parameters of each leg
    pub transport_params: Vec<P>,
}

impl<P: Serialize> Sender<P> {
    /// Converts the transport parameters to a different type.
    ///
    /// Fails if the parameters are not supported by that type.
    pub fn convert_params<Q: DeserializeOwned>(self) -> Result<Sender<Q>, serde_json::Error> {
        Ok(Sender {
            transport_params: convert(&self.transport_params)?,
            receiver_id: self.receiver_id,
            master_enable: self.master_enable,
            activation: self.activation,
        })
    }
}

/// The body of `PATCH /single/senders/{senderId}/staged`.
///
/// Missing attributes remain unchanged. See the [module documentation](crate::is_05) regarding the
/// type of the transport parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, bound(deserialize = "P: Deserialize<'de>"))]
pub struct SenderPatch<P = TransportParams> {
    /// The receiver data is sent to, `None` unless it is an NMOS receiver and the transport is unicast
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub receiver_id: Option<Option<Uuid>>,
    /// Whether the sender is enabled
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
impl<P> Default for SenderPatch<P> {
    fn default() -> Self {
        Self {
            receiver_id: None,
            master_enable: None,
            activation: None,
            transport_params: None,
        }
    }
}

impl<P: Serialize> SenderPatch<P> {
    /// Converts the transport parameters to a different type.
    ///
    /// Fails if the parameters are not supported by that type.
    pub fn convert_params<Q: DeserializeOwned>(self) -> Result<SenderPatch<Q>, serde_json::Error> {
        Ok(SenderPatch {
            transport_params: match &self.transport_params {
                Some(params) => Some(convert(params)?),
                None => None,
            },
            receiver_id: self.receiver_id,
            master_enable: self.master_enable,
            activation: self.activation,
        })
    }
}

use super::{ActivationRequest, TransportParams, convert, present};
use crate::common::{Activation, required_nullable};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

/// The staged or active parameters of a receiver.
///
/// See the [module documentation](crate::is_05) regarding the type of the transport parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receiver<P = TransportParams> {
    /// The sender data is received from, `None` unless it is an NMOS sender
    #[serde(deserialize_with = "required_nullable")]
    pub sender_id: Option<Uuid>,
    /// Whether the receiver is enabled
    pub master_enable: bool,
    /// State of the activation
    pub activation: Activation,
    /// Transport file, e.g. an SDP file
    pub transport_file: TransportFile,
    /// Parameters of each leg
    pub transport_params: Vec<P>,
}

impl<P: Serialize> Receiver<P> {
    /// Converts the transport parameters to a different type.
    ///
    /// Fails if the parameters are not supported by that type.
    pub fn convert_params<Q: DeserializeOwned>(self) -> Result<Receiver<Q>, serde_json::Error> {
        Ok(Receiver {
            transport_params: convert(&self.transport_params)?,
            sender_id: self.sender_id,
            master_enable: self.master_enable,
            activation: self.activation,
            transport_file: self.transport_file,
        })
    }
}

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
    pub transport_file: Option<TransportFile>,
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

/// A file describing how to connect to a sender.
///
/// Either both attributes are set or neither.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransportFile {
    /// Content of the file
    #[serde(deserialize_with = "required_nullable")]
    pub data: Option<String>,
    /// Media type of the file, e.g. `application/sdp`
    #[serde(rename = "type", deserialize_with = "required_nullable")]
    pub media_type: Option<String>,
}

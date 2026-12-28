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

pub use super::shared::{
    AudioChannel, AudioSource, ChannelSymbol, Clock, ClockName, CodedAudioFlow, CodedVideoFlow,
    Colorspace, ComponentName, ControlType, DeviceType, DidSdid, ErrorResponse, Format,
    GenericFlow, GenericSource, InterlaceMode, InternalClock, InvalidClockName, LldpId, MediaType,
    Protocol, PtpClock, PtpVersion, RawAudioFlow, RawVideoFlow, ReceiverSubscription, ResourceCore,
    SdiAncillaryFlow, SenderSubscription, TransferCharacteristic, Transport, VideoAttributes,
    VideoComponent,
};
pub use device::*;
pub use flow::*;
pub use node::*;
pub use receiver::*;
pub use resource::*;
pub use sender::*;
pub use source::*;

use crate::common::ApiVersion;

/// The API version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 3);

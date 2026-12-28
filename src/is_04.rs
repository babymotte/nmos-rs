//! AMWA IS-04: Discovery & Registration
//!
//! Each supported API version has its own module, since the resources differ between versions. The
//! modules have the same structure:
//!
//! * `Node`, `Device`, `Source`, `Flow`, `Sender` and `Receiver` are the resources that make up the
//!   data model. `Resource` is any one of them.
//! * `node_api`, `registration_api` and `query_api` contain the requests and responses which are
//!   specific to the respective API.
//!
//! Types which didn't change between versions are the same Rust type, e.g. [`v1_1::Clock`] and
//! [`v1_3::Clock`].
//!
//! # Leniency
//!
//! Attributes required by the JSON schemas must be present. The following constraints are *not*
//! enforced:
//!
//! * UUIDs are not checked for their version and variant
//! * URIs and hostnames are plain strings
//! * lists may be empty where the schema demands at least one element
//! * the media types in `ReceiverCaps` are not checked against the receiver's format
//! * values which were introduced by a later version are accepted, as the specification requires
//!   clients to handle them if the Query API translates resources from a later version

mod shared;

pub mod v1_0;
pub mod v1_1;
pub mod v1_2;
pub mod v1_3;

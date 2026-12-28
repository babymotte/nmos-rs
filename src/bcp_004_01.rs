//! AMWA BCP-004-01: NMOS Receiver Capabilities
//!
//! Receivers use constraint sets to describe which streams they accept. They are part of the `caps`
//! of an IS-04 receiver, and can be accessed by means of `ReceiverCaps::constraint_sets`:
//!
//! ```
//! use nmos_rs::{
//!     bcp_004_01::v1_0::{Parameter, StreamParameters},
//!     is_04::v1_3::ReceiverCaps,
//!     serde_json::Number,
//! };
//!
//! let caps: ReceiverCaps = serde_json::from_str(r#"{
//!     "media_types": ["audio/L24"],
//!     "version": "1605272395:492335100",
//!     "constraint_sets": [
//!         {
//!             "urn:x-nmos:cap:meta:label": "Low latency",
//!             "urn:x-nmos:cap:format:channel_count": { "maximum": 16 },
//!             "urn:x-nmos:cap:transport:packet_time": { "enum": [0.125] }
//!         },
//!         {
//!             "urn:x-nmos:cap:meta:label": "Standard",
//!             "urn:x-nmos:cap:format:channel_count": { "maximum": 8 },
//!             "urn:x-nmos:cap:transport:packet_time": { "enum": [1] }
//!         }
//!     ]
//! }"#)?;
//! let constraint_sets = caps.constraint_sets()?.expect("no constraint sets");
//!
//! let stream = StreamParameters::new().with(Parameter::ChannelCount, 8);
//! assert_eq!(constraint_sets.matching(&stream).len(), 2);
//!
//! // values from an SDP file can be parsed
//! let packet_time: Number = "1".parse()?;
//! let stream = stream.with(Parameter::PacketTime, packet_time);
//! let matching = constraint_sets.matching(&stream);
//! assert_eq!(matching.len(), 1);
//! assert_eq!(matching[0].label.as_deref(), Some("Standard"));
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! # Checking whether a receiver accepts a stream
//!
//! Constraint sets are not the only criterion. `Receiver::check_compatibility` also considers the
//! receiver's `transport`, `format`, `media_types` and `event_types`:
//!
//! ```
//! # use nmos_rs::{bcp_004_01::v1_0::*, is_04::v1_3::*};
//! # fn example(
//! #     receiver: Receiver, source: Source, flow: Flow, sender: Sender
//! # ) -> Result<(), serde_json::Error> {
//! // not part of IS-04, but of the SDP file
//! let additional = StreamParameters::new().with(Parameter::PacketTime, 1);
//!
//! let result = receiver.check_compatibility(&source, &flow, &sender, additional)?;
//! if result.is_compatible() {
//!     println!("compatible, but not checked: {:?}", result.unknown);
//! } else {
//!     for mismatch in &result.mismatches {
//!         println!("{mismatch}");
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! Parameters such as the packet time are only available from the transport file (e.g. an SDP file),
//! which this crate doesn't parse. They have to be added manually. Constraints on parameters which
//! are missing or not comparable are ignored, as recommended by the specification, but reported as
//! unknown.
//!
//! # Leniency
//!
//! `ReceiverCaps::constraint_sets` fails if the constraint sets are malformed or if the `version` is
//! missing. The receiver itself can be deserialized nonetheless. The following constraints are *not*
//! enforced:
//!
//! * constraint sets may be empty, and so may the list of permitted values of a constraint
//! * the preference may be outside of the permitted range
//! * the type of a constraint's values is not checked against the parameter
//!
//! Rational numbers must not be negative, in contrast to the schemas.

pub mod v1_0;

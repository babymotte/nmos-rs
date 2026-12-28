//! AMWA IS-05: Device Connection Management
//!
//! Each supported API version has its own module. Types which didn't change between versions are
//! the same Rust type. The modules have the same structure:
//!
//! * `Sender` and `Receiver` are the parameters of a sender or receiver, as returned by the
//!   `/staged` and `/active` endpoints.
//! * `SenderPatch` and `ReceiverPatch` are the corresponding `PATCH` requests to `/staged`.
//! * `Constraints` is the response of the `/constraints` endpoint.
//! * `BulkRequestItem` and `BulkResponseItem` are the elements of bulk requests and responses.
//!
//! # Transport parameters
//!
//! The transport parameters depend on the transport, which is not part of the JSON documents but
//! has to be known from elsewhere, e.g. from the `/transporttype` endpoint. That's why the types
//! containing them are generic. By default the parameters are an untyped map, which works for any
//! transport. If the transport is known, a specific type can be used instead, either right from the
//! start or by means of `convert_params`:
//!
//! ```
//! use nmos_rs::is_05::v1_1::{AutoOr, RtpSenderParams, SenderPatch};
//!
//! let json = r#"{ "transport_params": [{ "destination_port": "auto", "rtp_enabled": true }] }"#;
//!
//! let untyped: SenderPatch = serde_json::from_str(json)?;
//! let typed: SenderPatch<RtpSenderParams> = untyped.convert_params()?;
//!
//! let legs = typed.transport_params.unwrap();
//! assert_eq!(legs[0].destination_port, Some(AutoOr::Auto));
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! # Missing and `null` attributes
//!
//! In a `PATCH` request, a missing attribute remains unchanged, whereas `null` is a value. Attributes
//! which are both optional and nullable are therefore nested `Option`s: `None` is a missing
//! attribute, `Some(None)` is `null`.
//!
//! # Checking constraints
//!
//! With the `constraint-check` feature enabled, `SenderPatch` and `ReceiverPatch` have a method
//! `check_constraints` for checking the transport parameters against the constraints of a sender or
//! receiver.
//!
//! # Leniency
//!
//! Attributes which are required by the JSON schemas must be present, and unknown ones are rejected
//! where the schemas do so. The following constraints are *not* enforced:
//!
//! * UUIDs are not checked for their version and variant
//! * URIs, hostnames and regular expressions are plain strings
//! * numbers may be outside of the permitted range, e.g. `fec_block_width`
//! * lists may be empty where the schema demands at least one element
//! * the names and values of untyped transport parameters are not checked

mod shared;

pub mod v1_0;
pub mod v1_1;
pub mod v1_2;

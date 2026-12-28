//! AMWA IS-08: Audio Channel Mapping
//!
//! Each supported API version has its own module, which contains:
//!
//! * `Io`, the response of the `/io` endpoint, which describes all inputs and outputs. Its parts are
//!   also available from individual endpoints, e.g. `InputCaps` from `/inputs/{inputId}/caps`.
//! * `ActiveMap` and `ActiveOutputMap`, the current mapping of input to output channels.
//! * `MapActivationRequest`, the body of the `POST` request to change the mapping, and
//!   `MapActivations`, the scheduled changes.
//!
//! ```
//! use nmos_rs::is_08::v1_0::{ActivationRequest, MapActivationRequest, MapEntries, MapEntry};
//!
//! let mut action = MapEntries::new();
//! let output = action.entry("out1".to_owned()).or_default();
//! output.insert(0, MapEntry::routed("in1", 5));
//! output.insert(1, MapEntry::unrouted());
//!
//! let request = MapActivationRequest::new(ActivationRequest::immediate(), action);
//!
//! assert_eq!(
//!     serde_json::to_value(&request)?,
//!     serde_json::json!({
//!         "activation": { "mode": "activate_immediate", "requested_time": null },
//!         "action": {
//!             "out1": {
//!                 "0": { "input": "in1", "channel_index": 5 },
//!                 "1": { "input": null, "channel_index": null }
//!             }
//!         }
//!     })
//! );
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! # Checking constraints
//!
//! Inputs and outputs may restrict what can be routed. `MapActivationRequest` has a method
//! `check_constraints` for checking whether the resulting mapping respects these restrictions.
//!
//! # Leniency
//!
//! Attributes which are required by the JSON schemas must be present, and unknown ones are rejected
//! where the schemas do so. The following constraints are *not* enforced:
//!
//! * UUIDs are not checked for their version and variant
//! * the IDs of inputs, outputs and activations are plain strings
//! * lists may be empty where the schema demands at least one element, and may contain duplicates
//! * the mapping is not checked against the capabilities of the inputs and outputs, unless
//!   `check_constraints` is called
//!
//! On the other hand, some rules are enforced which are part of the specification's text, but not of
//! the schemas:
//!
//! * the `input` and `channel_index` of a map entry must either both be `null` or neither of them
//! * the same goes for the `id` and `type` of an input's parent
//! * inputs and outputs in the response of the `/io` endpoint must be complete

pub mod v1_0;

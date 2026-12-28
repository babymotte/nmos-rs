//! AMWA IS-09: System Parameters
//!
//! The System API provides parameters which are common to all nodes of a facility. Nodes fetch them
//! at start-up:
//!
//! ```
//! use nmos_rs::is_09::v1_0::Global;
//!
//! // the response to `GET /global`
//! let global: Global = serde_json::from_str(r#"{
//!     "id": "3b8be755-08ff-452b-b217-c9151eb21193",
//!     "version": "1441700172:318426300",
//!     "label": "ZBQ System",
//!     "description": "System Global Information for ZBQ",
//!     "tags": {},
//!     "is04": { "heartbeat_interval": 5 },
//!     "ptp": { "announce_receipt_timeout": 3, "domain_number": 127 },
//!     "syslogv2": { "hostname": "logger.example.com" }
//! }"#)?;
//!
//! assert_eq!(global.ptp.domain_number, 127);
//! assert_eq!(global.syslogv2_address(), Some(("logger.example.com", 6514)));
//! assert_eq!(global.syslog_address(), None);
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! # Leniency
//!
//! Attributes required by the JSON schemas must be present. Additional parameters, e.g. those
//! defined by the NMOS Parameter Registers, are available as `extensions`. The following constraints
//! are *not* enforced:
//!
//! * UUIDs are not checked for their version and variant
//! * hostnames are plain strings
//! * numbers may be outside of the permitted range, e.g. `heartbeat_interval`

pub mod v1_0;

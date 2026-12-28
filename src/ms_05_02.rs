//! AMWA MS-05-02: NMOS Control Framework
//!
//! The control framework describes devices as a tree of objects. Objects are instances of classes,
//! which define properties, methods and events. This module contains the datatypes of the
//! framework, and the identifiers and methods of its standard [classes](v1_0::classes). The
//! messages for accessing objects via WebSocket are in the `is_12` module.
//!
//! Types have the same names as in the specification:
//!
//! ```
//! use nmos_rs::ms_05_02::v1_0::{NcBlockMemberDescriptor, classes::nc_device_manager};
//!
//! // a member of the root block
//! let member: NcBlockMemberDescriptor = serde_json::from_str(r#"{
//!     "description": "Offers information about the product",
//!     "role": "DeviceManager",
//!     "oid": 2,
//!     "constantOid": true,
//!     "classId": [1, 3, 1],
//!     "userLabel": null,
//!     "owner": 1
//! }"#)?;
//!
//! assert!(member.class_id.is_or_derives_from(&nc_device_manager::CLASS_ID));
//! assert_eq!(nc_device_manager::properties::SERIAL_NUMBER.to_string(), "3p4");
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! # Differences from the specification
//!
//! * Derived datatypes contain the attributes of their parents.
//! * All method results are represented by [`NcMethodResult`](v1_0::NcMethodResult).
//! * Datatypes with several derived datatypes are enums, e.g.
//!   [`NcTouchpoint`](v1_0::NcTouchpoint).
//!
//! # Leniency
//!
//! All attributes of a datatype must be present, even if they are nullable. The only exception is
//! `isDeprecated`, which is missing in some of the examples of IS-12 and defaults to `false`.
//! Attributes of vendor specific datatypes derived from the standard ones are available as
//! `extensions`, except for those of element IDs, which are ignored. The following constraints are
//! *not* enforced:
//!
//! * names, URIs, regular expressions and version codes are plain strings
//! * class IDs may be any sequence of integers
//! * level and index of an element ID may be zero
//! * the values of properties don't have to satisfy the constraints of the device, see below
//!
//! # Constraints
//!
//! With the `constraint-check` feature enabled, `NcPropertyDescriptor` has the methods
//! `check_value` and `check_item`, which tell whether a value may be assigned to the property.
//! Controllers can use them before calling `Set`, and devices for validating the argument of such a
//! call. `NcParameterDescriptor` has the method `check_value` for the arguments of other methods.

pub mod v1_0;

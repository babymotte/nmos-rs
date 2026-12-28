//! AMWA MS-05-02: NMOS Control Framework
//!
//! The control framework describes devices as a tree of objects. Objects are instances of classes,
//! which define properties, methods and events. This module contains the datatypes of the
//! framework, and the identifiers, methods and descriptors of its standard
//! [classes](v1_0::classes). The messages for accessing objects via WebSocket are in the `is_12`
//! module.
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
//! # Descriptors
//!
//! The class manager of a device has to provide descriptors of all classes and datatypes. The
//! standard ones are available as functions, so devices only have to describe their own:
//!
//! ```
//! use nmos_rs::ms_05_02::v1_0::{
//!     NcClassDescriptor, class_descriptors, classes::nc_object, datatype_descriptors,
//! };
//!
//! // a class with a single property
//! let gain: NcClassDescriptor = serde_json::from_str(r#"{
//!     "description": "Changes the volume",
//!     "classId": [1, 2, 0, 1],
//!     "name": "GainControl",
//!     "fixedRole": null,
//!     "properties": [{
//!         "description": "Gain in dB",
//!         "id": { "level": 3, "index": 1 },
//!         "name": "gain",
//!         "typeName": "NcFloat32",
//!         "isReadOnly": false,
//!         "isNullable": false,
//!         "isSequence": false,
//!         "isDeprecated": false,
//!         "constraints": null
//!     }],
//!     "methods": [],
//!     "events": []
//! }"#)?;
//!
//! // the properties of the class manager
//! let mut control_classes = class_descriptors();
//! control_classes.push(gain);
//! let datatypes = datatype_descriptors();
//! # assert!(datatypes.iter().any(|datatype| datatype.name == "NcFloat32"));
//!
//! // the result of `GetControlClass` with `includeInherited`
//! let class = control_classes.last().unwrap().with_inherited(&control_classes).unwrap();
//! let names: Vec<_> = class.properties.iter().map(|property| property.name.as_str()).collect();
//! assert_eq!(names[..3], ["gain", "enabled", "classId"]);
//! assert_eq!(class.events[0].id, nc_object::events::PROPERTY_CHANGED);
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! BCP-008-01, BCP-008-02 and IS-14 define further classes and datatypes. Their modules have
//! functions of the same names, which don't include the descriptors of this module. Those of the two
//! BCP-008 modules overlap. If a device uses both, duplicates can be removed by sorting:
//! `control_classes.sort_by(|a, b| a.class_id.cmp(&b.class_id))` and `control_classes.dedup()`,
//! likewise for datatypes with their `name`.
//!
//! The descriptors correspond to the models published by AMWA, except for the descriptions, which
//! are not normative. The primitive datatypes don't have any models. Properties are described as
//! they are defined by the specification. If a device imposes further constraints on a property of a
//! standard class, it should use
//! [runtime constraints](v1_0::classes::nc_object::properties::RUNTIME_PROPERTY_CONSTRAINTS) rather
//! than changing the descriptor.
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

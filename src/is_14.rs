//! AMWA IS-14: Device Configuration
//!
//! The Configuration API provides access to the objects defined by MS-05-02 via HTTP, see the
//! [`ms_05_02`](crate::ms_05_02) module. In addition to individual properties and methods, it
//! supports the backup and restoration of the whole device. Its URL is advertised by the control
//! `urn:x-nmos:control:configuration/v1.0` of an IS-04 device.
//!
//! All responses other than [lists](v1_0::ResourceListEntry) of resources are represented by
//! [`NcMethodResult`](crate::ms_05_02::v1_0::NcMethodResult), including those reporting an error.
//! These are the bodies of requests and the types to use for
//! [`into_value`](crate::ms_05_02::v1_0::NcMethodResult::into_value):
//!
//! | Request below `/rolePaths/{rolePath}` | Body | Value of the response |
//! |---|---|---|
//! | `GET /descriptor` | | [`NcClassDescriptor`](crate::ms_05_02::v1_0::NcClassDescriptor) |
//! | `GET /properties/{propertyId}/descriptor` | | [`NcDatatypeDescriptor`](crate::ms_05_02::v1_0::NcDatatypeDescriptor) |
//! | `GET /properties/{propertyId}/value` | | depends on the property |
//! | `PUT /properties/{propertyId}/value` | [`PropertyValueRequest`](v1_0::PropertyValueRequest) | `()` |
//! | `PATCH /methods/{methodId}` | [`MethodRequest`](v1_0::MethodRequest) | [`Method::Value`](crate::ms_05_02::v1_0::Method::Value) |
//! | `GET /bulkProperties` | [query parameters](v1_0::BulkPropertiesQuery) | [`NcBulkPropertiesHolder`](v1_0::NcBulkPropertiesHolder) |
//! | `PATCH /bulkProperties` (validate), `PUT /bulkProperties` (restore) | [`BulkPropertiesRequest`](v1_0::BulkPropertiesRequest) | `Vec<`[`NcObjectPropertiesSetValidation`](v1_0::NcObjectPropertiesSetValidation)`>` |
//!
//! ```
//! use nmos_rs::is_14::v1_0::{
//!     BulkPropertiesRequest, NcBulkPropertiesHolder, NcObjectPropertiesSetValidation,
//!     NcRestoreMode, NcRestoreValidationStatus,
//! };
//! use nmos_rs::ms_05_02::v1_0::NcMethodResult;
//!
//! // the response to `GET /rolePaths/root/bulkProperties` is a backup of the device
//! let response: NcMethodResult = serde_json::from_str(r#"{
//!     "status": 200,
//!     "value": {
//!         "validationFingerprint": "v1.0",
//!         "values": [{
//!             "path": ["root"],
//!             "dependencyPaths": [],
//!             "allowedMembersClasses": [],
//!             "values": [{
//!                 "id": { "level": 1, "index": 6 },
//!                 "descriptor": null,
//!                 "value": "My device"
//!             }],
//!             "isRebuildable": false
//!         }]
//!     }
//! }"#)?;
//! let backup: NcBulkPropertiesHolder = response.into_value().unwrap();
//!
//! // the body of `PUT /rolePaths/root/bulkProperties` for restoring it
//! let request = BulkPropertiesRequest::new(backup, true, NcRestoreMode::Modify);
//! # assert_eq!(serde_json::to_value(&request)?["arguments"]["restoreMode"], 0);
//!
//! // the response tells whether this was successful for each of the objects
//! let response: NcMethodResult = serde_json::from_str(r#"{
//!     "status": 200,
//!     "value": [{ "path": ["root"], "status": 200, "notices": [], "statusMessage": null }]
//! }"#)?;
//! let objects: Vec<NcObjectPropertiesSetValidation> = response.into_value().unwrap();
//! assert!(objects.iter().all(|object| object.status == NcRestoreValidationStatus::Ok));
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! If the device has a bulk properties manager, its class manager has to include the descriptors
//! returned by [`class_descriptors`](v1_0::class_descriptors) and
//! [`datatype_descriptors`](v1_0::datatype_descriptors).
//!
//! # Leniency
//!
//! All attributes of datatypes must be present, even if they are nullable. This also applies to the
//! arguments of a [`BulkPropertiesRequest`](v1_0::BulkPropertiesRequest), which are required by the
//! specification, but not by the JSON schema. Additional attributes are available as `extensions`.
//! The following constraints are *not* enforced:
//!
//! * the values of properties and the arguments of methods don't have to be of the right type
//! * role paths don't have to start with the root block, and may occur more than once in a data set
//! * roles in URLs and lists don't have to be percent-encoded, see [`RolePath`](v1_0::RolePath)

pub mod v1_0;

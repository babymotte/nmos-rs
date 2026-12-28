//! AMWA BCP-008-02: NMOS Sender Status
//!
//! Devices report the health of each sender by means of an MS-05-02 object of the class
//! [`NcSenderMonitor`](v1_0::classes::nc_sender_monitor). There are statuses for several domains
//! and an overall status. This module contains the identifiers and methods of the class and the
//! datatypes of its properties. The `is_12` module has the messages for accessing the object.
//!
//! ```
//! use nmos_rs::bcp_008_02::v1_0::{
//!     NcLinkStatus, NcOverallStatus, NcSynchronizationStatus, NcTransmissionStatus,
//!     NcEssenceStatus, SenderStatuses, classes::nc_status_monitor, sender_id,
//! };
//! use nmos_rs::ms_05_02::v1_0::{NcPropertyChangedEventData, NcTouchpoint};
//!
//! // a controller finds out which sender is being monitored
//! let touchpoints: Vec<NcTouchpoint> = serde_json::from_str(r#"[{
//!     "contextNamespace": "x-nmos",
//!     "resource": { "resourceType": "sender", "id": "9bfe1101-5513-45fa-ae3b-7e668e317bd5" }
//! }]"#)?;
//! assert_eq!(
//!     sender_id(&touchpoints).unwrap().to_string(),
//!     "9bfe1101-5513-45fa-ae3b-7e668e317bd5"
//! );
//!
//! // a device determines the overall status and notifies its subscribers
//! let statuses = SenderStatuses {
//!     link: NcLinkStatus::SomeDown,
//!     transmission: NcTransmissionStatus::Healthy,
//!     external_synchronization: NcSynchronizationStatus::NotUsed,
//!     essence: NcEssenceStatus::Healthy,
//! };
//! assert_eq!(statuses.overall(), NcOverallStatus::PartiallyHealthy);
//! let event_data = NcPropertyChangedEventData::value_changed(
//!     nc_status_monitor::properties::OVERALL_STATUS,
//!     u16::from(statuses.overall()),
//! );
//! # assert_eq!(event_data.value, 2);
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! The descriptors to be provided by the class manager of the device are returned by
//! [`class_descriptors`](v1_0::class_descriptors) and
//! [`datatype_descriptors`](v1_0::datatype_descriptors).
//!
//! Types which are also used by BCP-008-01 are the same in both modules.
//!
//! The rules regarding the time at which a change of a status is reported are up to the device, see
//! the [specification](https://specs.amwa.tv/bcp-008-02/).

pub mod v1_0;

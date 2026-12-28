//! AMWA BCP-008-01: NMOS Receiver Status Monitoring
//!
//! Devices report the health of each receiver by means of an MS-05-02 object of the class
//! [`NcReceiverMonitor`](v1_0::classes::nc_receiver_monitor). There are statuses for several
//! domains and an overall status. This module contains the identifiers and methods of the class and
//! the datatypes of its properties. The `is_12` module has the messages for accessing the object.
//!
//! ```
//! use nmos_rs::bcp_008_01::v1_0::{
//!     NcLinkStatus, NcOverallStatus, NcSynchronizationStatus, NcConnectionStatus, NcStreamStatus,
//!     ReceiverStatuses, classes::nc_status_monitor, receiver_id,
//! };
//! use nmos_rs::ms_05_02::v1_0::{NcPropertyChangedEventData, NcTouchpoint};
//!
//! // a controller finds out which receiver is being monitored
//! let touchpoints: Vec<NcTouchpoint> = serde_json::from_str(r#"[{
//!     "contextNamespace": "x-nmos",
//!     "resource": { "resourceType": "receiver", "id": "82fdc03f-76c7-4989-9d05-3ea2cc98875e" }
//! }]"#)?;
//! assert_eq!(
//!     receiver_id(&touchpoints).unwrap().to_string(),
//!     "82fdc03f-76c7-4989-9d05-3ea2cc98875e"
//! );
//!
//! // a device determines the overall status and notifies its subscribers
//! let statuses = ReceiverStatuses {
//!     link: NcLinkStatus::SomeDown,
//!     connection: NcConnectionStatus::Healthy,
//!     external_synchronization: NcSynchronizationStatus::NotUsed,
//!     stream: NcStreamStatus::Healthy,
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
//! Types which are also used by BCP-008-02 are the same in both modules.
//!
//! The rules regarding the time at which a change of a status is reported are up to the device, see
//! the [specification](https://specs.amwa.tv/bcp-008-01/).

pub mod v1_0;

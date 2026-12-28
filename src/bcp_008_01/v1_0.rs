//! AMWA BCP-008-01 v1.0, see <https://specs.amwa.tv/bcp-008-01/branches/v1.0.x>

#[doc(inline)]
pub use crate::bcp_008::{
    DEFAULT_STATUS_REPORTING_DELAY, Health, INTERNAL_SYNCHRONIZATION_SOURCE, NcCounter,
    NcLinkStatus, NcOverallStatus, NcSynchronizationStatus,
};

use crate::bcp_008::{self, find_resource, status};
use crate::ms_05_02::v1_0::{
    NcClassDescriptor, NcDatatypeDescriptor, NcTouchpoint, NcTouchpointResourceNmosType, NcUuid,
    model,
};

status! {
    /// Status of the reception of packets.
    NcConnectionStatus {
        /// The receiver is inactive. This is a neutral status
        Inactive = 0 => None,
        /// All required packets are received without any form of loss recovery
        Healthy = 1 => Some(Health::Healthy),
        /// All required packets are received, but by means of loss recovery, e.g. a redundant leg
        /// or FEC
        PartiallyHealthy = 2 => Some(Health::PartiallyHealthy),
        /// No packets are received, or there are unrecoverable errors
        Unhealthy = 3 => Some(Health::Unhealthy),
    }
}

status! {
    /// Status of the validity of the received stream.
    NcStreamStatus {
        /// The receiver is inactive. This is a neutral status
        Inactive = 0 => None,
        /// The stream can be decoded without errors
        Healthy = 1 => Some(Health::Healthy),
        /// The stream can be decoded, but it is inconsistent with the expectations of the device
        PartiallyHealthy = 2 => Some(Health::PartiallyHealthy),
        /// The stream cannot be decoded
        Unhealthy = 3 => Some(Health::Unhealthy),
    }
}

/// All domain specific statuses of a receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReceiverStatuses {
    /// Link status
    pub link: NcLinkStatus,
    /// Connection status
    pub connection: NcConnectionStatus,
    /// External synchronization status
    pub external_synchronization: NcSynchronizationStatus,
    /// Stream status
    pub stream: NcStreamStatus,
}

impl ReceiverStatuses {
    /// The overall status.
    ///
    /// It is inactive if the connection or stream status is. Otherwise it corresponds to the least
    /// healthy status, ignoring those which are neutral or unknown.
    pub fn overall(&self) -> NcOverallStatus {
        if self.connection == NcConnectionStatus::Inactive
            || self.stream == NcStreamStatus::Inactive
        {
            return NcOverallStatus::Inactive;
        }
        NcOverallStatus::of_active([
            self.link.health(),
            self.connection.health(),
            self.external_synchronization.health(),
            self.stream.health(),
        ])
    }
}

/// The standard descriptors of `NcStatusMonitor` and `NcReceiverMonitor`, see
/// [`ms_05_02`](crate::ms_05_02::v1_0::class_descriptors).
///
/// The former is also used by BCP-008-02. Devices which support both specifications have to remove the
/// duplicate.
pub fn class_descriptors() -> Vec<NcClassDescriptor> {
    vec![
        classes::nc_status_monitor::descriptor(),
        classes::nc_receiver_monitor::descriptor(),
    ]
}

/// The standard descriptors of the datatypes used by the classes, except for those of MS-05-02, see
/// [`ms_05_02`](crate::ms_05_02::v1_0::datatype_descriptors).
///
/// Some of them are also used by BCP-008-02. Devices which support both specifications have to remove the
/// duplicates.
pub fn datatype_descriptors() -> Vec<NcDatatypeDescriptor> {
    let mut datatypes = bcp_008::datatype_descriptors();
    datatypes.extend([
        model::enum_type!(NcConnectionStatus "Status of the reception of packets" {
            Inactive = 0 "The receiver is inactive. This is a neutral status",
            Healthy = 1 "All required packets are received without any form of loss recovery",
            PartiallyHealthy = 2
                "All required packets are received, but by means of loss recovery, e.g. a \
                 redundant leg or FEC",
            Unhealthy = 3 "No packets are received, or there are unrecoverable errors",
        }),
        model::enum_type!(NcStreamStatus "Status of the validity of the received stream" {
            Inactive = 0 "The receiver is inactive. This is a neutral status",
            Healthy = 1 "The stream can be decoded without errors",
            PartiallyHealthy = 2
                "The stream can be decoded, but it is inconsistent with the expectations of the \
                 device",
            Unhealthy = 3 "The stream cannot be decoded",
        }),
    ]);
    datatypes
}

/// The ID of the IS-04 receiver being monitored, given the
/// [touchpoints](crate::ms_05_02::v1_0::classes::nc_object::properties::TOUCHPOINTS) of the
/// monitor.
///
/// Every monitor must have exactly one such touchpoint, which can be created by means of
/// [`NcTouchpoint::nmos`].
pub fn receiver_id(touchpoints: &[NcTouchpoint]) -> Option<NcUuid> {
    find_resource(touchpoints, NcTouchpointResourceNmosType::Receiver)
}

/// The classes: identifiers, descriptors, and the arguments of their methods.
///
/// There is a module for each class. It doesn't contain the elements inherited from the parent
/// class.
pub mod classes {
    #[doc(inline)]
    pub use crate::bcp_008::nc_status_monitor;

    /// `NcReceiverMonitor`: monitors a receiver. It is derived from
    /// [`NcStatusMonitor`](nc_status_monitor).
    pub mod nc_receiver_monitor {
        use super::super::*;
        use crate::ms_05_02::v1_0::{
            Method, NcClassId, NcMethodId, NcPropertyId,
            classes::{methods, properties},
            model,
        };
        use serde::{Deserialize, Serialize};

        /// ID of the class.
        pub const CLASS_ID: NcClassId = NcClassId::from_static(&[1, 2, 2, 1]);

        properties! {
            /// Link status: [`NcLinkStatus`]
            LINK_STATUS = 4 p 1,
            /// Message for the link status: `Option<String>`
            LINK_STATUS_MESSAGE = 4 p 2,
            /// Number of transitions to a less healthy link status: `u64`
            LINK_STATUS_TRANSITION_COUNTER = 4 p 3,
            /// Connection status: [`NcConnectionStatus`]
            CONNECTION_STATUS = 4 p 4,
            /// Message for the connection status: `Option<String>`
            CONNECTION_STATUS_MESSAGE = 4 p 5,
            /// Number of transitions to a less healthy connection status: `u64`
            CONNECTION_STATUS_TRANSITION_COUNTER = 4 p 6,
            /// External synchronization status: [`NcSynchronizationStatus`]
            EXTERNAL_SYNCHRONIZATION_STATUS = 4 p 7,
            /// Message for the external synchronization status: `Option<String>`
            EXTERNAL_SYNCHRONIZATION_STATUS_MESSAGE = 4 p 8,
            /// Number of transitions to a less healthy external synchronization status: `u64`
            EXTERNAL_SYNCHRONIZATION_STATUS_TRANSITION_COUNTER = 4 p 9,
            /// ID of the synchronization source: `Option<String>`. `null` if there is none, and
            /// [`INTERNAL_SYNCHRONIZATION_SOURCE`] if external synchronization is not used
            SYNCHRONIZATION_SOURCE_ID = 4 p 10,
            /// Stream status: [`NcStreamStatus`]
            STREAM_STATUS = 4 p 11,
            /// Message for the stream status: `Option<String>`
            STREAM_STATUS_MESSAGE = 4 p 12,
            /// Number of transitions to a less healthy stream status: `u64`
            STREAM_STATUS_TRANSITION_COUNTER = 4 p 13,
            /// Whether an activation resets all counters and status messages, writable: `bool`.
            /// Initially `true`
            AUTO_RESET_COUNTERS_AND_MESSAGES = 4 p 14,
        }

        methods! {
            /// Gets the counters of packets that never arrived. Empty if the device can't detect
            /// them.
            GetLostPacketCounters = 4 m 1 {} -> Vec<NcCounter>,
            /// Gets the counters of packets that arrived too late. Empty if the device can't detect
            /// them.
            GetLatePacketCounters = 4 m 2 {} -> Vec<NcCounter>,
            /// Resets all counters and status messages.
            ResetCountersAndMessages = 4 m 3 {} -> (),
        }

        model::descriptor! {
            NcReceiverMonitor "Monitors a receiver"
            properties {
                linkStatus = LINK_STATUS: NcLinkStatus [read_only] "Link status",
                linkStatusMessage = LINK_STATUS_MESSAGE: NcString [read_only nullable]
                    "Message for the link status",
                linkStatusTransitionCounter = LINK_STATUS_TRANSITION_COUNTER: NcUint64 [read_only]
                    "Number of transitions to a less healthy link status",
                connectionStatus = CONNECTION_STATUS: NcConnectionStatus [read_only]
                    "Connection status",
                connectionStatusMessage = CONNECTION_STATUS_MESSAGE: NcString [read_only nullable]
                    "Message for the connection status",
                connectionStatusTransitionCounter =
                    CONNECTION_STATUS_TRANSITION_COUNTER: NcUint64 [read_only]
                        "Number of transitions to a less healthy connection status",
                externalSynchronizationStatus =
                    EXTERNAL_SYNCHRONIZATION_STATUS: NcSynchronizationStatus [read_only]
                        "External synchronization status",
                externalSynchronizationStatusMessage =
                    EXTERNAL_SYNCHRONIZATION_STATUS_MESSAGE: NcString [read_only nullable]
                        "Message for the external synchronization status",
                externalSynchronizationStatusTransitionCounter =
                    EXTERNAL_SYNCHRONIZATION_STATUS_TRANSITION_COUNTER: NcUint64 [read_only]
                        "Number of transitions to a less healthy external synchronization status",
                synchronizationSourceId = SYNCHRONIZATION_SOURCE_ID: NcString [read_only nullable]
                    "ID of the synchronization source. It is null if there is none, and \
                     \"internal\" if external synchronization is not used",
                streamStatus = STREAM_STATUS: NcStreamStatus [read_only] "Stream status",
                streamStatusMessage = STREAM_STATUS_MESSAGE: NcString [read_only nullable]
                    "Message for the stream status",
                streamStatusTransitionCounter =
                    STREAM_STATUS_TRANSITION_COUNTER: NcUint64 [read_only]
                        "Number of transitions to a less healthy stream status",
                autoResetCountersAndMessages = AUTO_RESET_COUNTERS_AND_MESSAGES: NcBoolean
                    "Whether an activation resets all counters and status messages. Initially true",
            }
            methods {
                GetLostPacketCounters -> NcMethodResultCounters
                    "Gets the counters of packets that never arrived. Empty if the device can't \
                     detect them" {}
                GetLatePacketCounters -> NcMethodResultCounters
                    "Gets the counters of packets that arrived too late. Empty if the device \
                     can't detect them" {}
                ResetCountersAndMessages -> NcMethodResult
                    "Resets all counters and status messages" {}
            }
            events {}
        }
    }
}

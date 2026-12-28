//! AMWA BCP-008-02 v1.0, see <https://specs.amwa.tv/bcp-008-02/branches/v1.0.x>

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
    /// Status of the transmission of the stream.
    NcTransmissionStatus {
        /// The sender is inactive. This is a neutral status
        Inactive = 0 => None,
        /// The stream is transmitted without any errors
        Healthy = 1 => Some(Health::Healthy),
        /// The stream is transmitted, but there are recoverable errors
        PartiallyHealthy = 2 => Some(Health::PartiallyHealthy),
        /// There are unrecoverable errors
        Unhealthy = 3 => Some(Health::Unhealthy),
    }
}

status! {
    /// Status of the validity of the transmitted essence.
    NcEssenceStatus {
        /// The sender is inactive. This is a neutral status
        Inactive = 0 => None,
        /// The essence is valid
        Healthy = 1 => Some(Health::Healthy),
        /// The essence is suitable for transmission, but there are errors
        PartiallyHealthy = 2 => Some(Health::PartiallyHealthy),
        /// There is no essence, or it is not suitable for transmission
        Unhealthy = 3 => Some(Health::Unhealthy),
    }
}

/// All domain specific statuses of a sender.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SenderStatuses {
    /// Link status
    pub link: NcLinkStatus,
    /// Transmission status
    pub transmission: NcTransmissionStatus,
    /// External synchronization status
    pub external_synchronization: NcSynchronizationStatus,
    /// Essence status
    pub essence: NcEssenceStatus,
}

impl SenderStatuses {
    /// The overall status.
    ///
    /// It is inactive if the transmission or essence status is. Otherwise it corresponds to the
    /// least healthy status, ignoring those which are neutral or unknown.
    pub fn overall(&self) -> NcOverallStatus {
        if self.transmission == NcTransmissionStatus::Inactive
            || self.essence == NcEssenceStatus::Inactive
        {
            return NcOverallStatus::Inactive;
        }
        NcOverallStatus::of_active([
            self.link.health(),
            self.transmission.health(),
            self.external_synchronization.health(),
            self.essence.health(),
        ])
    }
}

/// The standard descriptors of `NcStatusMonitor` and `NcSenderMonitor`, see
/// [`ms_05_02`](crate::ms_05_02::v1_0::class_descriptors).
///
/// The former is also used by BCP-008-01. Devices which support both specifications have to remove the
/// duplicate.
pub fn class_descriptors() -> Vec<NcClassDescriptor> {
    vec![
        classes::nc_status_monitor::descriptor(),
        classes::nc_sender_monitor::descriptor(),
    ]
}

/// The standard descriptors of the datatypes used by the classes, except for those of MS-05-02, see
/// [`ms_05_02`](crate::ms_05_02::v1_0::datatype_descriptors).
///
/// Some of them are also used by BCP-008-01. Devices which support both specifications have to remove the
/// duplicates.
pub fn datatype_descriptors() -> Vec<NcDatatypeDescriptor> {
    let mut datatypes = bcp_008::datatype_descriptors();
    datatypes.extend([
        model::enum_type!(NcEssenceStatus "Status of the validity of the transmitted essence" {
            Inactive = 0 "The sender is inactive. This is a neutral status",
            Healthy = 1 "The essence is valid",
            PartiallyHealthy = 2 "The essence is suitable for transmission, but there are errors",
            Unhealthy = 3 "There is no essence, or it is not suitable for transmission",
        }),
        model::enum_type!(NcTransmissionStatus "Status of the transmission of the stream" {
            Inactive = 0 "The sender is inactive. This is a neutral status",
            Healthy = 1 "The stream is transmitted without any errors",
            PartiallyHealthy = 2 "The stream is transmitted, but there are recoverable errors",
            Unhealthy = 3 "There are unrecoverable errors",
        }),
    ]);
    datatypes
}

/// The ID of the IS-04 sender being monitored, given the
/// [touchpoints](crate::ms_05_02::v1_0::classes::nc_object::properties::TOUCHPOINTS) of the
/// monitor.
///
/// Every monitor must have exactly one such touchpoint, which can be created by means of
/// [`NcTouchpoint::nmos`].
pub fn sender_id(touchpoints: &[NcTouchpoint]) -> Option<NcUuid> {
    find_resource(touchpoints, NcTouchpointResourceNmosType::Sender)
}

/// The classes: identifiers, descriptors, and the arguments of their methods.
///
/// There is a module for each class. It doesn't contain the elements inherited from the parent
/// class.
pub mod classes {
    #[doc(inline)]
    pub use crate::bcp_008::nc_status_monitor;

    /// `NcSenderMonitor`: monitors a sender. It is derived from
    /// [`NcStatusMonitor`](nc_status_monitor).
    pub mod nc_sender_monitor {
        use super::super::*;
        use crate::ms_05_02::v1_0::{
            Method, NcClassId, NcMethodId, NcPropertyId,
            classes::{methods, properties},
            model,
        };
        use serde::{Deserialize, Serialize};

        /// ID of the class.
        pub const CLASS_ID: NcClassId = NcClassId::from_static(&[1, 2, 2, 2]);

        properties! {
            /// Link status: [`NcLinkStatus`]
            LINK_STATUS = 4 p 1,
            /// Message for the link status: `Option<String>`
            LINK_STATUS_MESSAGE = 4 p 2,
            /// Number of transitions to a less healthy link status: `u64`
            LINK_STATUS_TRANSITION_COUNTER = 4 p 3,
            /// Transmission status: [`NcTransmissionStatus`]
            TRANSMISSION_STATUS = 4 p 4,
            /// Message for the transmission status: `Option<String>`
            TRANSMISSION_STATUS_MESSAGE = 4 p 5,
            /// Number of transitions to a less healthy transmission status: `u64`
            TRANSMISSION_STATUS_TRANSITION_COUNTER = 4 p 6,
            /// External synchronization status: [`NcSynchronizationStatus`]
            EXTERNAL_SYNCHRONIZATION_STATUS = 4 p 7,
            /// Message for the external synchronization status: `Option<String>`
            EXTERNAL_SYNCHRONIZATION_STATUS_MESSAGE = 4 p 8,
            /// Number of transitions to a less healthy external synchronization status: `u64`
            EXTERNAL_SYNCHRONIZATION_STATUS_TRANSITION_COUNTER = 4 p 9,
            /// ID of the synchronization source: `Option<String>`. `null` if there is none, and
            /// [`INTERNAL_SYNCHRONIZATION_SOURCE`] if external synchronization is not used
            SYNCHRONIZATION_SOURCE_ID = 4 p 10,
            /// Essence status: [`NcEssenceStatus`]
            ESSENCE_STATUS = 4 p 11,
            /// Message for the essence status: `Option<String>`
            ESSENCE_STATUS_MESSAGE = 4 p 12,
            /// Number of transitions to a less healthy essence status: `u64`
            ESSENCE_STATUS_TRANSITION_COUNTER = 4 p 13,
            /// Whether an activation resets all counters and status messages, writable: `bool`.
            /// Initially `true`
            AUTO_RESET_COUNTERS_AND_MESSAGES = 4 p 14,
        }

        methods! {
            /// Gets the counters of transmission errors. Empty if the device can't detect them.
            GetTransmissionErrorCounters = 4 m 1 {} -> Vec<NcCounter>,
            /// Resets all counters and status messages.
            ResetCountersAndMessages = 4 m 2 {} -> (),
        }

        model::descriptor! {
            NcSenderMonitor "Monitors a sender"
            properties {
                linkStatus = LINK_STATUS: NcLinkStatus [read_only] "Link status",
                linkStatusMessage = LINK_STATUS_MESSAGE: NcString [read_only nullable]
                    "Message for the link status",
                linkStatusTransitionCounter = LINK_STATUS_TRANSITION_COUNTER: NcUint64 [read_only]
                    "Number of transitions to a less healthy link status",
                transmissionStatus = TRANSMISSION_STATUS: NcTransmissionStatus [read_only]
                    "Transmission status",
                transmissionStatusMessage =
                    TRANSMISSION_STATUS_MESSAGE: NcString [read_only nullable]
                        "Message for the transmission status",
                transmissionStatusTransitionCounter =
                    TRANSMISSION_STATUS_TRANSITION_COUNTER: NcUint64 [read_only]
                        "Number of transitions to a less healthy transmission status",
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
                essenceStatus = ESSENCE_STATUS: NcEssenceStatus [read_only] "Essence status",
                essenceStatusMessage = ESSENCE_STATUS_MESSAGE: NcString [read_only nullable]
                    "Message for the essence status",
                essenceStatusTransitionCounter =
                    ESSENCE_STATUS_TRANSITION_COUNTER: NcUint64 [read_only]
                        "Number of transitions to a less healthy essence status",
                autoResetCountersAndMessages = AUTO_RESET_COUNTERS_AND_MESSAGES: NcBoolean
                    "Whether an activation resets all counters and status messages. Initially true",
            }
            methods {
                GetTransmissionErrorCounters -> NcMethodResultCounters
                    "Gets the counters of transmission errors. Empty if the device can't detect \
                     them" {}
                ResetCountersAndMessages -> NcMethodResult
                    "Resets all counters and status messages" {}
            }
            events {}
        }
    }
}

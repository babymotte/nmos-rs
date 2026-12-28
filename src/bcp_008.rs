//! Types shared by BCP-008-01 and BCP-008-02.

use crate::common::{Extensions, open_int_enum, required_nullable};
use crate::ms_05_02::v1_0::{
    NcDatatypeDescriptor, NcTouchpoint, NcTouchpointResourceNmosType, NcUuid, model,
};
use serde::{Deserialize, Serialize};

/// The initial value of
/// [`STATUS_REPORTING_DELAY`](nc_status_monitor::properties::STATUS_REPORTING_DELAY) in seconds.
pub const DEFAULT_STATUS_REPORTING_DELAY: u32 = 3;

/// The ID of the synchronization source if external synchronization is not used.
pub const INTERNAL_SYNCHRONIZATION_SOURCE: &str = "internal";

/// The common meaning of the domain specific statuses. Less healthy values are greater.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Health {
    /// Healthy
    Healthy,
    /// Partially healthy
    PartiallyHealthy,
    /// Unhealthy
    Unhealthy,
}

/// Defines a status and its relation to `Health`.
macro_rules! status {
    (
        $(#[$meta:meta])*
        $name:ident {
            $($(#[$variant_meta:meta])* $variant:ident = $value:literal => $health:expr,)+
        }
    ) => {
        crate::common::open_int_enum! {
            $(#[$meta])*
            $name { $($(#[$variant_meta])* $variant = $value,)+ }
        }

        impl $name {
            /// The health expressed by this status. `None` if it is neutral or unknown.
            pub fn health(self) -> Option<Health> {
                match self {
                    $(Self::$variant => $health,)+
                    Self::Other(_) => None,
                }
            }

            /// Whether this status is less healthy than the previous one, i.e. whether the
            /// transition counter has to be incremented. This is never the case if one of them is
            /// neutral or unknown.
            pub fn is_less_healthy_than(self, previous: Self) -> bool {
                match (previous.health(), self.health()) {
                    (Some(previous), Some(health)) => health > previous,
                    _ => false,
                }
            }
        }
    };
}
pub(crate) use status;

open_int_enum! {
    /// Combination of all domain specific statuses.
    NcOverallStatus {
        /// The sender or receiver is inactive
        Inactive = 0,
        /// All statuses are healthy or neutral
        Healthy = 1,
        /// The least healthy status is partially healthy
        PartiallyHealthy = 2,
        /// The least healthy status is unhealthy
        Unhealthy = 3,
    }
}

impl NcOverallStatus {
    /// Combines the domain specific statuses of an active sender or receiver.
    pub(crate) fn of_active(healths: impl IntoIterator<Item = Option<Health>>) -> Self {
        match healths.into_iter().flatten().max() {
            None | Some(Health::Healthy) => Self::Healthy,
            Some(Health::PartiallyHealthy) => Self::PartiallyHealthy,
            Some(Health::Unhealthy) => Self::Unhealthy,
        }
    }
}

status! {
    /// Status of the network interfaces used by a sender or receiver.
    NcLinkStatus {
        /// All interfaces are up, equivalent to healthy
        AllUp = 1 => Some(Health::Healthy),
        /// Some interfaces are down, equivalent to partially healthy
        SomeDown = 2 => Some(Health::PartiallyHealthy),
        /// All interfaces are down, equivalent to unhealthy
        AllDown = 3 => Some(Health::Unhealthy),
    }
}

status! {
    /// Status of the external synchronization.
    NcSynchronizationStatus {
        /// External synchronization is not used, or the device itself is the source. This is a
        /// neutral status
        NotUsed = 0 => None,
        /// Locked to a source
        Healthy = 1 => Some(Health::Healthy),
        /// Locked to a source, but it is not provided by all of the expected interfaces or has just
        /// changed
        PartiallyHealthy = 2 => Some(Health::PartiallyHealthy),
        /// Not locked to a source
        Unhealthy = 3 => Some(Health::Unhealthy),
    }
}

/// A counter, e.g. of the packets lost on a network interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NcCounter {
    /// Name
    pub name: String,
    /// Value
    pub value: u64,
    /// Description
    #[serde(deserialize_with = "required_nullable")]
    pub description: Option<String>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The ID of the first IS-04 resource of the given type.
pub(crate) fn find_resource(
    touchpoints: &[NcTouchpoint],
    resource_type: NcTouchpointResourceNmosType,
) -> Option<NcUuid> {
    touchpoints.iter().find_map(|touchpoint| match touchpoint {
        NcTouchpoint::Nmos(nmos) if nmos.resource.resource_type == resource_type => {
            Some(nmos.resource.id)
        }
        _ => None,
    })
}

/// The descriptors of the datatypes used by both specifications.
pub(crate) fn datatype_descriptors() -> Vec<NcDatatypeDescriptor> {
    vec![
        model::struct_type!(NcCounter "A counter, e.g. of the packets lost on a network interface" {
            name: NcString "Name",
            value: NcUint64 "Value",
            description: NcString [nullable] "Description",
        }),
        model::enum_type!(NcLinkStatus
            "Status of the network interfaces used by a sender or receiver" {
            AllUp = 1 "All interfaces are up, equivalent to healthy",
            SomeDown = 2 "Some interfaces are down, equivalent to partially healthy",
            AllDown = 3 "All interfaces are down, equivalent to unhealthy",
        }),
        model::struct_type!(NcMethodResultCounters: NcMethodResult
            "Method result containing counters" {
            value: NcCounter [sequence] "The counters",
        }),
        model::enum_type!(NcOverallStatus "Combination of all domain specific statuses" {
            Inactive = 0 "The sender or receiver is inactive",
            Healthy = 1 "All statuses are healthy or neutral",
            PartiallyHealthy = 2 "The least healthy status is partially healthy",
            Unhealthy = 3 "The least healthy status is unhealthy",
        }),
        model::enum_type!(NcSynchronizationStatus "Status of the external synchronization" {
            NotUsed = 0
                "External synchronization is not used, or the device itself is the source. This \
                 is a neutral status",
            Healthy = 1 "Locked to a source",
            PartiallyHealthy = 2
                "Locked to a source, but it is not provided by all of the expected interfaces or \
                 has just changed",
            Unhealthy = 3 "Not locked to a source",
        }),
    ]
}

/// `NcStatusMonitor`: the base class of all status monitors. It is derived from `NcWorker`.
pub mod nc_status_monitor {
    use crate::ms_05_02::v1_0::{NcClassId, NcPropertyId, classes::properties, model};

    /// ID of the class.
    pub const CLASS_ID: NcClassId = NcClassId::from_static(&[1, 2, 2]);

    properties! {
        /// Overall status: [`NcOverallStatus`](super::super::NcOverallStatus)
        OVERALL_STATUS = 3 p 1,
        /// Message for the overall status: `Option<String>`
        OVERALL_STATUS_MESSAGE = 3 p 2,
        /// Delay in seconds before a transition to a healthier status is reported, writable: `u32`.
        /// Also the time after an activation during which statuses are reported as healthy
        STATUS_REPORTING_DELAY = 3 p 3,
    }

    model::descriptor! {
        NcStatusMonitor "The base class of all status monitors"
        properties {
            overallStatus = OVERALL_STATUS: NcOverallStatus [read_only] "Overall status",
            overallStatusMessage = OVERALL_STATUS_MESSAGE: NcString [read_only nullable]
                "Message for the overall status",
            statusReportingDelay = STATUS_REPORTING_DELAY: NcUint32
                "Delay in seconds before a transition to a healthier status is reported. Also the \
                 time after an activation during which statuses are reported as healthy",
        }
        methods {}
        events {}
    }
}

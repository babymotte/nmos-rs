use crate::{models::*, spec::round_trip_unchecked};
use nmos_rs::bcp_008_01::v1_0::{
    classes::{nc_receiver_monitor, nc_status_monitor},
    *,
};
use nmos_rs::ms_05_02::v1_0::{
    Method, NcClassDescriptor, NcDatatypeDescriptor, NcMethodResult, NcTouchpoint,
    NcTouchpointResourceNmosChannelMappingType, NcTouchpointResourceNmosType, classes::nc_worker,
};
use serde_json::json;

const HEALTHY: ReceiverStatuses = ReceiverStatuses {
    link: NcLinkStatus::AllUp,
    connection: NcConnectionStatus::Healthy,
    external_synchronization: NcSynchronizationStatus::Healthy,
    stream: NcStreamStatus::Healthy,
};

#[test]
fn models_are_supported() {
    for (_, model) in models("classes") {
        round_trip_unchecked::<NcClassDescriptor>(model);
    }
    for (_, model) in models("datatypes") {
        round_trip_unchecked::<NcDatatypeDescriptor>(model);
    }
}

#[test]
fn class_ids() {
    assert_eq!(class(&nc_status_monitor::CLASS_ID).name, "NcStatusMonitor");
    assert_eq!(
        class(&nc_receiver_monitor::CLASS_ID).name,
        "NcReceiverMonitor"
    );
    assert!(nc_receiver_monitor::CLASS_ID.is_or_derives_from(&nc_status_monitor::CLASS_ID));
    assert!(nc_status_monitor::CLASS_ID.is_or_derives_from(&nc_worker::CLASS_ID));
}

#[test]
fn properties() {
    check_properties!(nc_status_monitor: OVERALL_STATUS, OVERALL_STATUS_MESSAGE,
        STATUS_REPORTING_DELAY,);
    check_properties!(nc_receiver_monitor: LINK_STATUS, LINK_STATUS_MESSAGE,
        LINK_STATUS_TRANSITION_COUNTER, CONNECTION_STATUS, CONNECTION_STATUS_MESSAGE,
        CONNECTION_STATUS_TRANSITION_COUNTER, EXTERNAL_SYNCHRONIZATION_STATUS,
        EXTERNAL_SYNCHRONIZATION_STATUS_MESSAGE,
        EXTERNAL_SYNCHRONIZATION_STATUS_TRANSITION_COUNTER, SYNCHRONIZATION_SOURCE_ID,
        STREAM_STATUS, STREAM_STATUS_MESSAGE, STREAM_STATUS_TRANSITION_COUNTER,
        AUTO_RESET_COUNTERS_AND_MESSAGES,);
}

#[test]
fn methods() {
    use nc_receiver_monitor::*;

    let checked = [
        check_method::<GetLostPacketCounters>(CLASS_ID, "NcMethodResultCounters", json!({})),
        check_method::<GetLatePacketCounters>(CLASS_ID, "NcMethodResultCounters", json!({})),
        check_method::<ResetCountersAndMessages>(CLASS_ID, "NcMethodResult", json!({})),
    ];
    assert_eq!(checked.len(), class(&CLASS_ID).methods.len());
    assert_eq!(class(&nc_status_monitor::CLASS_ID).methods, []);
    // no arguments are an empty object rather than null
    assert_eq!(
        serde_json::to_value(ResetCountersAndMessages {}).unwrap(),
        json!({})
    );
}

#[test]
fn counters() {
    let json = json!({ "name": "NIC1", "value": u64::MAX, "description": null });
    let counter: NcCounter = check_struct("NcCounter", json.clone());
    assert_eq!(counter.value, u64::MAX);

    let result = NcMethodResult::with_value(&json!([json])).unwrap();
    let counters: <nc_receiver_monitor::GetLostPacketCounters as Method>::Value =
        result.into_value().unwrap();
    assert_eq!(counters, [counter]);
}

#[test]
fn enums() {
    check_enum::<NcOverallStatus>("NcOverallStatus");
    check_enum::<NcLinkStatus>("NcLinkStatus");
    check_enum::<NcSynchronizationStatus>("NcSynchronizationStatus");
    check_enum::<NcConnectionStatus>("NcConnectionStatus");
    check_enum::<NcStreamStatus>("NcStreamStatus");
}

#[test]
fn health() {
    // the numerical values have the same meaning for all statuses
    for value in 0..=4 {
        let expected = match value {
            1 => Some(Health::Healthy),
            2 => Some(Health::PartiallyHealthy),
            3 => Some(Health::Unhealthy),
            _ => None,
        };
        assert_eq!(NcLinkStatus::from(value).health(), expected);
        assert_eq!(NcSynchronizationStatus::from(value).health(), expected);
        assert_eq!(NcConnectionStatus::from(value).health(), expected);
        assert_eq!(NcStreamStatus::from(value).health(), expected);
    }
}

#[test]
fn transitions() {
    use NcConnectionStatus::*;

    let all = [Inactive, Healthy, PartiallyHealthy, Unhealthy, Other(4)];
    for from in all {
        for to in all {
            let expected = matches!(
                (from, to),
                (Healthy, PartiallyHealthy | Unhealthy) | (PartiallyHealthy, Unhealthy)
            );
            assert_eq!(
                to.is_less_healthy_than(from),
                expected,
                "{from:?} -> {to:?}"
            );
        }
    }
}

#[test]
fn overall_status() {
    use NcOverallStatus::*;

    assert_eq!(HEALTHY.overall(), Healthy);
    for (statuses, expected) in [
        (
            ReceiverStatuses {
                external_synchronization: NcSynchronizationStatus::NotUsed,
                ..HEALTHY
            },
            Healthy,
        ),
        (
            ReceiverStatuses {
                external_synchronization: NcSynchronizationStatus::PartiallyHealthy,
                ..HEALTHY
            },
            PartiallyHealthy,
        ),
        (
            ReceiverStatuses {
                link: NcLinkStatus::SomeDown,
                ..HEALTHY
            },
            PartiallyHealthy,
        ),
        (
            ReceiverStatuses {
                connection: NcConnectionStatus::Unhealthy,
                ..HEALTHY
            },
            Unhealthy,
        ),
        (
            ReceiverStatuses {
                stream: NcStreamStatus::Unhealthy,
                ..HEALTHY
            },
            Unhealthy,
        ),
        // the least healthy status wins
        (
            ReceiverStatuses {
                link: NcLinkStatus::SomeDown,
                stream: NcStreamStatus::Unhealthy,
                ..HEALTHY
            },
            Unhealthy,
        ),
        // problems do not matter as long as the receiver is inactive
        (
            ReceiverStatuses {
                link: NcLinkStatus::AllDown,
                connection: NcConnectionStatus::Inactive,
                stream: NcStreamStatus::Inactive,
                ..HEALTHY
            },
            Inactive,
        ),
    ] {
        assert_eq!(statuses.overall(), expected, "{statuses:?}");
    }
}

#[test]
fn monitored_receiver() {
    let id = "82fdc03f-76c7-4989-9d05-3ea2cc98875e".parse().unwrap();
    let other = "8a7bb1c1-4a82-4fd9-a4fb-96f68f560831".parse().unwrap();
    let touchpoints = [
        NcTouchpoint::nmos_channel_mapping(
            NcTouchpointResourceNmosChannelMappingType::Input,
            other,
            "input1",
        ),
        NcTouchpoint::nmos(NcTouchpointResourceNmosType::Device, other),
        NcTouchpoint::nmos(NcTouchpointResourceNmosType::Receiver, id),
    ];
    assert_eq!(receiver_id(&touchpoints), Some(id));
    assert_eq!(receiver_id(&touchpoints[..2]), None);
}

#[test]
fn standard_descriptors() {
    check_class_descriptors(&["1.2.2", "1.2.2.1"], class_descriptors());
    check_datatype_descriptors(
        &[
            "NcCounter",
            "NcLinkStatus",
            "NcMethodResultCounters",
            "NcOverallStatus",
            "NcSynchronizationStatus",
            "NcConnectionStatus",
            "NcStreamStatus",
        ],
        datatype_descriptors(),
    );
    check_references(class_descriptors(), datatype_descriptors());
}

#[cfg(feature = "bcp-008-02")]
#[test]
fn combination_with_bcp_008_02() {
    use nmos_rs::bcp_008_02::v1_0 as bcp_008_02;

    let mut classes = class_descriptors();
    classes.extend(bcp_008_02::class_descriptors());
    classes.sort_by(|a, b| a.class_id.cmp(&b.class_id));
    classes.dedup();
    let mut datatypes = datatype_descriptors();
    datatypes.extend(bcp_008_02::datatype_descriptors());
    datatypes.sort_by(|a, b| a.name.cmp(&b.name));
    datatypes.dedup();

    check_class_descriptors(&[], classes.clone());
    check_datatype_descriptors(&[], datatypes.clone());
    check_references(classes, datatypes);
}

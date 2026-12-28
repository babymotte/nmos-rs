use crate::common::{Spec, add_requested_time, check_typed_params, receiver_patch, string_set};
use nmos_rs::is_05::v1_0::*;
use serde_json::json;

const SPEC: Spec = Spec("is-05/v1.0");

common_tests!(
    SPEC,
    [
        ("base-get-200", "connectionapi-base", &BASE),
        ("bulk-base-get-200", "connectionapi-bulk", &BULK),
        ("single-root", "connectionapi-single", &SINGLE),
        ("sender-resource-get-200", "connectionapi-sender", &SENDER),
        (
            "receiver-resource-get-200",
            "connectionapi-receiver",
            &RECEIVER
        ),
    ]
);

#[test]
fn partial_transport_file() {
    let patch = json!({ "transport_file": { "data": null } });
    let patch: ReceiverPatch = SPEC.round_trip("receiver-stage-schema", patch);
    let file = patch.transport_file.unwrap();
    assert_eq!((file.data, file.media_type), (Some(None), None));
}

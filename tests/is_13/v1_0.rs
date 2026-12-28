use crate::spec::{Spec, string_set};
use nmos_rs::is_13::v1_0::*;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::fmt::Debug;

const SPEC: Spec = Spec("is-13/v1.0");
const GROUP_HINT: &str = "urn:x-nmos:tag:grouphint/v1.0";

fn resource(attributes: Value) -> Value {
    let mut resource = SPEC.example("annotationapi-node-resource-get-200");
    for (name, value) in attributes.as_object().unwrap() {
        resource[name] = value.clone();
    }
    resource
}

#[track_caller]
fn rejected<T: DeserializeOwned + Debug>(schema: &str, json: Value) {
    assert!(SPEC.validate(schema, &json).is_err(), "{json}");
    assert!(serde_json::from_value::<T>(json.clone()).is_err(), "{json}");
}

#[test]
fn all_examples() {
    for name in SPEC.example_names() {
        let json = SPEC.example(&name);
        match name.as_str() {
            "annotationapi-base-get-200" => {
                SPEC.validate("annotationapi-base", &json!(BASE)).unwrap();
                assert_eq!(json, json!(BASE));
            }
            "annotationapi-node-base-get-200" => {
                SPEC.validate("annotationapi-node-base", &json!(NODE))
                    .unwrap();
                assert_eq!(string_set(json), string_set(json!(NODE)));
            }
            "annotationapi-node-resource-get-200" => {
                let resource: Resource = SPEC.round_trip("resource_core", json);
                assert_eq!(resource.core.label, "host1");
                assert_eq!(resource, resource.core.clone().into());
            }
            "annotationapi-node-resources-get-200" => {
                let list: Vec<ResourceListEntry> = SPEC.round_trip("resource-list", json);
                assert_eq!(list.len(), 6);
            }
            "annotationapi-node-resource-patch" => {
                let patch: ResourcePatch = SPEC.round_trip("resource_core_patch", json);
                let expected = ResourcePatch::default()
                    .with_label("fave node")
                    .with_description("my favourite node");
                assert_eq!(patch, expected);
            }
            "annotationapi-node-resource-patch-tags" => {
                let patch: ResourcePatch = SPEC.round_trip("resource_core_patch", json);
                let expected = ResourcePatch::default()
                    .with_tag("studio", ["HQ2"])
                    .with_tag_reset("location");
                assert_eq!(patch, expected);
            }
            _ => panic!("example {name} is not tested"),
        }
    }
}

#[test]
fn resources() {
    let json = resource(json!({ "tags": { "a": [], "b": ["1", "2"] }, "x": 1 }));
    let parsed: Resource = SPEC.round_trip("resource_core", json);
    assert_eq!(parsed.extensions.len(), 1);

    for name in ["id", "version", "label", "description", "tags"] {
        let mut json = resource(json!({}));
        json.as_object_mut().unwrap().remove(name);
        rejected::<Resource>("resource_core", json);
        // these are only nullable in patches
        rejected::<Resource>("resource_core", resource(json!({ name: null })));
    }
    rejected::<Resource>("resource_core", resource(json!({ "tags": { "a": null } })));
}

#[test]
fn resource_lists() {
    let schema = "resource-list";
    SPEC.round_trip::<Vec<ResourceListEntry>>(schema, json!([]));
    for entry in ["5fbec3b1-1b0f-417d-9059-8b94a47197ed", "a/", "/", ""] {
        rejected::<Vec<ResourceListEntry>>(schema, json!([entry]));
    }
}

#[test]
fn patches() {
    let schema = "resource_core_patch";
    for json in [
        json!({}),
        json!({ "label": "" }),
        json!({ "label": null }),
        json!({ "description": null, "tags": {} }),
        json!({ "tags": { "a": [], "b": null, "c": ["1", "2"] } }),
    ] {
        SPEC.round_trip::<ResourcePatch>(schema, json);
    }
    let all = json!({ "label": null, "description": null, "tags": null });
    let patch: ResourcePatch = SPEC.round_trip(schema, all);
    assert_eq!(patch, ResourcePatch::reset_all());

    for json in [
        json!({ "label": 1 }),
        json!({ "tags": [] }),
        json!({ "tags": { "a": "1" } }),
        json!({ "tags": { "a": [1] } }),
        json!({ "tags": { "a": [null] } }),
        json!({ "version": "1:0" }),
        json!({ "x": 1 }),
        json!(null),
    ] {
        rejected::<ResourcePatch>(schema, json);
    }
}

#[test]
fn errors() {
    for debug in [json!(null), json!("details")] {
        let json = json!({ "code": 500, "error": "tag is read-only", "debug": debug });
        SPEC.round_trip::<ErrorResponse>("error", json);
    }
    rejected::<ErrorResponse>("error", json!({ "code": 500, "error": "" }));
}

/// Applies a patch to a resource which has some changed, some additional and some read-only tags.
fn apply(patch: Value) -> Result<ResourceCore, ReadOnlyTagError> {
    let json = resource(json!({
        "label": "label",
        "description": "description",
        "tags": { "default": ["changed"], "added": ["1"], GROUP_HINT: ["a:b"] },
    }));
    let original = serde_json::from_value::<Resource>(json).unwrap().core;
    let defaults = Annotations {
        label: "default label".to_owned(),
        description: String::new(),
        tags: serde_json::from_value(json!({
            "default": ["0"], "removed": ["2"], GROUP_HINT: ["ignored:c"],
        }))
        .unwrap(),
    };
    let patch: ResourcePatch = SPEC.round_trip("resource_core_patch", patch);
    let mut core = original.clone();
    let result = patch.apply_to(&mut core, &defaults, is_read_only_tag);
    // neither of these is affected
    assert_eq!((core.id, core.version), (original.id, original.version));
    if result.is_err() {
        assert_eq!(core, original);
    }
    result.map(|()| core)
}

#[test]
fn apply_label_and_description() {
    let core = apply(json!({})).unwrap();
    assert_eq!(core.label, "label");
    assert_eq!(core.description, "description");
    assert_eq!(core.tags.len(), 3);

    let core = apply(json!({ "label": "new", "description": null })).unwrap();
    assert_eq!(core.label, "new");
    assert_eq!(core.description, "");
    assert_eq!(core.tags.len(), 3);

    let core = apply(json!({ "label": null, "description": "new" })).unwrap();
    assert_eq!(core.label, "default label");
    assert_eq!(core.description, "new");
}

#[test]
fn apply_tags() {
    let tags = |patch| json!(apply(json!({ "tags": patch })).unwrap().tags);
    let unchanged = json!({ "default": ["changed"], "added": ["1"], GROUP_HINT: ["a:b"] });
    assert_eq!(tags(json!({})), unchanged);
    assert_eq!(tags(json!({ "unknown": null })), unchanged);
    assert_eq!(
        tags(json!({ "default": null, "added": null, "removed": null, "new": ["3", "4"] })),
        json!({ "default": ["0"], "removed": ["2"], "new": ["3", "4"], GROUP_HINT: ["a:b"] })
    );
    // an empty list is not the same as a reset
    assert_eq!(
        tags(json!({ "default": [], "added": ["5"] })),
        json!({ "default": [], "added": ["5"], GROUP_HINT: ["a:b"] })
    );
    // read-only tags are kept
    assert_eq!(
        tags(json!(null)),
        json!({ "default": ["0"], "removed": ["2"], GROUP_HINT: ["a:b"] })
    );
}

#[test]
fn read_only_tags() {
    for values in [json!(["c:d"]), json!(null)] {
        let error = apply(json!({ "label": "new", "tags": { "added": null, GROUP_HINT: values } }))
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "tag `urn:x-nmos:tag:grouphint/v1.0` is read-only"
        );
    }
    assert!(is_read_only_tag("urn:x-nmos:tag:asset:function/v1.0"));
    assert!(!is_read_only_tag("urn:x-nmos:tag:user:asset"));
    assert!(!is_read_only_tag("location"));
}

#[test]
fn setting_tags_replaces_reset() {
    let patch = ResourcePatch::reset_all().with_tag("a", ["1"]);
    assert_eq!(
        serde_json::to_value(patch).unwrap(),
        json!({ "label": null, "description": null, "tags": { "a": ["1"] } })
    );
}

#[cfg(feature = "is-04")]
#[test]
fn apply_to_is_04_resource() {
    use nmos_rs::is_04::v1_3::Device;

    let mut device: Device = serde_json::from_value(json!({
        "id": "3b8be755-08ff-452b-b217-c9151eb21193",
        "version": "1:0",
        "label": "",
        "description": "",
        "tags": {},
        "type": "urn:x-nmos:device:generic",
        "node_id": "3b8be755-08ff-452b-b217-c9151eb21194",
        "senders": [],
        "receivers": [],
        "controls": []
    }))
    .unwrap();
    ResourcePatch::default()
        .with_label("new")
        .apply_to(&mut device.core, &Annotations::default(), is_read_only_tag)
        .unwrap();
    assert_eq!(device.core.label, "new");
}

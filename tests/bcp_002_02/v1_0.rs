use crate::spec::Spec;
use nmos_rs::{bcp_002_02::v1_0::*, common::Tags};
use serde_json::{Value, json};

const SPEC: Spec = Spec("bcp-002-02/v1.0");
const REGISTER: Spec = Spec("parameter-registers/tags");

fn validate(tags: &Tags) -> Result<(), String> {
    REGISTER.validate("tags_register", &json!(tags))
}

#[test]
fn tags_are_registered() {
    let schema = REGISTER.schema("tags_register");
    for name in [MANUFACTURER, PRODUCT, INSTANCE_ID, FUNCTION] {
        assert!(!schema["properties"][name].is_null(), "{name}");
    }
}

#[test]
fn all_examples() {
    let names = SPEC.example_names();
    assert_eq!(names.len(), 2);
    let mut count = 0;
    for name in names {
        let Value::Array(resources) = SPEC.example(&name) else {
            panic!("not an array: {name}");
        };
        for resource in resources {
            let tags: Tags = serde_json::from_value(resource["tags"].clone()).unwrap();
            validate(&tags).unwrap();
            let info = AssetInfo::from_tags(&tags);
            assert_eq!(info.manufacturer.as_deref(), Some("Vendor-A"));
            assert!(info.product.is_some() && info.instance_id.is_some());
            assert_eq!(info.functions.is_empty(), name.contains("nodes"));

            let mut output = Tags::new();
            info.insert_into(&mut output);
            assert_eq!(output, tags);
            count += 1;
        }
    }
    assert_eq!(count, 8);
}

#[test]
fn replace() {
    let location = ("location".to_owned(), vec!["Studio 1".to_owned()]);
    let mut tags = Tags::from([location.clone()]);
    let info = AssetInfo::new("Acme", "Widget Pro", "1")
        .with_function("Encoder")
        .with_function("Decoder");
    info.insert_into(&mut tags);
    validate(&tags).unwrap();
    assert_eq!(tags[FUNCTION], ["Encoder", "Decoder"]);
    assert_eq!(AssetInfo::from_tags(&tags), info);

    let node = AssetInfo::new("Acme", "Widget", "2");
    node.insert_into(&mut tags);
    validate(&tags).unwrap();
    assert_eq!(AssetInfo::from_tags(&tags), node);

    AssetInfo::default().insert_into(&mut tags);
    assert_eq!(tags, Tags::from([location]));
}

/// Incomplete or ambiguous information is still accessible.
#[test]
fn invalid_tags() {
    let tags = Tags::from([
        (MANUFACTURER.to_owned(), vec![]),
        (PRODUCT.to_owned(), vec!["a".to_owned(), "b".to_owned()]),
    ]);
    assert!(validate(&tags).is_err());
    let expected = AssetInfo {
        product: Some("a".to_owned()),
        ..Default::default()
    };
    assert_eq!(AssetInfo::from_tags(&tags), expected);
}

use crate::models::models;
use nmos_rs::ms_05_02::v1_0::*;
use serde_json::{Value, json};

fn constraints(json: Value) -> NcParameterConstraints {
    serde_json::from_value(json).unwrap()
}

fn number(minimum: Value, maximum: Value, step: Value) -> Value {
    json!({ "defaultValue": null, "minimum": minimum, "maximum": maximum, "step": step })
}

fn string(max_characters: Value, pattern: Value) -> Value {
    json!({ "defaultValue": null, "maxCharacters": max_characters, "pattern": pattern })
}

fn runtime(index: u16, mut constraints: Value) -> NcPropertyConstraints {
    constraints["propertyId"] = json!({ "level": 3, "index": index });
    serde_json::from_value(constraints).unwrap()
}

/// A property with the ID 3p1.
fn property(type_name: Option<&str>, attributes: Value) -> NcPropertyDescriptor {
    let mut json = json!({
        "description": null, "id": { "level": 3, "index": 1 }, "name": "test",
        "typeName": type_name, "isReadOnly": false, "isNullable": false, "isSequence": false,
        "isDeprecated": false, "constraints": null
    });
    for (name, value) in attributes.as_object().unwrap() {
        json[name] = value.clone();
    }
    serde_json::from_value(json).unwrap()
}

fn typedef(
    name: &str,
    parent: &str,
    is_sequence: bool,
    constraints: Value,
) -> NcDatatypeDescriptor {
    serde_json::from_value(json!({
        "description": null, "name": name, "type": 1, "parentType": parent,
        "isSequence": is_sequence, "constraints": constraints
    }))
    .unwrap()
}

/// All datatypes of the framework. They don't include primitive ones.
fn standard_datatypes() -> Vec<NcDatatypeDescriptor> {
    models("datatypes")
        .into_values()
        .map(|model| serde_json::from_value(model).unwrap())
        .collect()
}

#[track_caller]
fn accepts(property: &NcPropertyDescriptor, datatypes: &[NcDatatypeDescriptor], value: Value) {
    property.check_value(&value, &[], datatypes).unwrap();
}

#[track_caller]
fn rejects(
    property: &NcPropertyDescriptor,
    datatypes: &[NcDatatypeDescriptor],
    value: Value,
) -> String {
    let error = property.check_value(&value, &[], datatypes).unwrap_err();
    error.to_string()
}

#[test]
fn minimum_and_maximum() {
    let range = constraints(number(json!(-10), json!(10.5), json!(null)));
    for value in [
        json!(-10),
        json!(-10.0),
        json!(0.123),
        json!(10),
        json!(10.5),
    ] {
        range.check(&value).unwrap();
    }
    assert_eq!(
        range.check(&json!(-11)).unwrap_err().to_string(),
        "is -11, but the minimum is -10"
    );
    assert_eq!(
        range.check(&json!(11)).unwrap_err().to_string(),
        "is 11, but the maximum is 10.5"
    );

    // there is no loss of precision
    let range = constraints(number(json!(null), json!(u64::MAX - 1), json!(null)));
    range.check(&json!(u64::MAX - 1)).unwrap();
    range.check(&json!(u64::MAX)).unwrap_err();
}

#[test]
fn step() {
    let null = Value::Null;
    for (minimum, maximum, step, value, expected) in [
        // relative to the minimum
        (json!(1), json!(9), json!(4), json!(5), true),
        (json!(1), json!(9), json!(4), json!(4), false),
        (json!(-5), null.clone(), json!(3), json!(1), true),
        (json!(-5), null.clone(), json!(3), json!(0), false),
        // relative to the maximum
        (null.clone(), json!(10), json!(4), json!(2), true),
        (null.clone(), json!(10), json!(4), json!(4), false),
        // relative to zero
        (null.clone(), null.clone(), json!(4), json!(-4), true),
        (null.clone(), null.clone(), json!(4), json!(5), false),
        // rounding errors
        (json!(0), json!(1), json!(0.1), json!(0.3), true),
        (json!(0), json!(1), json!(0.1), json!(0.1 + 0.2), true),
        (json!(-0.3), json!(1), json!(0.1), json!(0), true),
        (json!(-80), json!(20), json!(0.1), json!(-3.3), true),
        (json!(0), json!(1), json!(0.1), json!(0.35), false),
        (json!(0), json!(1), json!(0.1), json!(0.300001), false),
        // single precision
        (
            json!(0),
            json!(1),
            json!(0.1),
            json!(f64::from(0.3_f32)),
            true,
        ),
        (
            json!(-80),
            json!(20),
            json!(0.1),
            json!(f64::from(-3.3_f32)),
            true,
        ),
        (
            json!(0),
            json!(1),
            json!(0.1),
            json!(f64::from(0.35_f32)),
            false,
        ),
        // the tolerance doesn't depend on the number of steps
        (json!(0), null.clone(), json!(0.5), json!(1e9 + 0.5), true),
        (json!(0), null.clone(), json!(0.5), json!(1e9 + 0.25), false),
        // large integers
        (json!(0), null.clone(), json!(2), json!(u64::MAX - 1), true),
        (json!(0), null.clone(), json!(2), json!(u64::MAX), false),
        (
            json!(i64::MIN),
            null.clone(),
            json!(1),
            json!(u64::MAX),
            true,
        ),
        // meaningless steps
        (json!(0), null.clone(), json!(0), json!(0.123), true),
        (json!(0), null.clone(), json!(-2), json!(3), true),
        (json!(0), null.clone(), json!(0.0), json!(3), true),
    ] {
        let json = number(minimum, maximum, step);
        assert_eq!(
            constraints(json.clone()).check(&value).is_ok(),
            expected,
            "{value}: {json}"
        );
    }

    let error = constraints(number(json!(1), null, json!(4)))
        .check(&json!(4))
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "is 4, but has to be a multiple of 4, starting at 1"
    );
}

#[test]
fn strings() {
    // characters, not bytes
    let short = constraints(string(json!(3), json!(null)));
    short.check(&json!("äöü")).unwrap();
    assert_eq!(
        short.check(&json!("abcd")).unwrap_err().to_string(),
        "has 4 characters, but the maximum is 3"
    );

    // the whole string has to match, with or without anchors
    for pattern in ["[a-z]+|[0-9]+", "^([a-z]+|[0-9]+)$"] {
        let constraints = constraints(string(json!(null), json!(pattern)));
        constraints.check(&json!("abc")).unwrap();
        constraints.check(&json!("123")).unwrap();
        for value in ["", "abc1", "1abc", "abc\n"] {
            assert!(matches!(
                constraints.check(&json!(value)),
                Err(Violation::PatternMismatch { .. })
            ));
        }
    }

    for pattern in ["(", "a)(b", "(?=a)"] {
        assert_eq!(
            constraints(string(json!(null), json!(pattern))).check(&json!("a")),
            Err(Violation::UnsupportedPattern {
                pattern: pattern.to_owned()
            })
        );
    }
}

#[test]
fn kind_of_constraints() {
    let number = constraints(number(json!(0), json!(null), json!(null)));
    let string = constraints(string(json!(1), json!(null)));
    let base = constraints(json!({ "defaultValue": 1 }));
    assert_eq!(
        number.check(&json!("0")).unwrap_err().to_string(),
        "is \"0\", but has to be of type number"
    );
    assert!(matches!(
        string.check(&json!(0)),
        Err(Violation::WrongType { .. })
    ));
    assert_eq!(number.check(&json!(null)), Err(Violation::NotNullable));
    for value in [json!(null), json!("abc"), json!([1])] {
        base.check(&value).unwrap();
    }
    runtime(
        1,
        json!({ "defaultValue": null, "maxCharacters": 1, "pattern": null }),
    )
    .check(&json!("ab"))
    .unwrap_err();
}

#[test]
fn primitive_types() {
    for (name, valid, invalid) in [
        (
            "NcBoolean",
            vec![json!(true)],
            vec![json!(0), json!("true")],
        ),
        (
            "NcInt16",
            vec![json!(-32768), json!(32767)],
            vec![json!(-32769), json!(32768), json!(1.5), json!("1")],
        ),
        (
            "NcInt32",
            vec![json!(i32::MIN), json!(i32::MAX)],
            vec![json!(2_147_483_648_u32)],
        ),
        (
            "NcInt64",
            vec![json!(i64::MIN), json!(i64::MAX)],
            vec![json!(u64::MAX)],
        ),
        (
            "NcUint16",
            vec![json!(0), json!(65535)],
            vec![json!(-1), json!(65536)],
        ),
        (
            "NcUint32",
            vec![json!(u32::MAX)],
            vec![json!(-1), json!(4_294_967_296_u64)],
        ),
        (
            "NcUint64",
            vec![json!(u64::MAX)],
            vec![json!(-1), json!(1e30)],
        ),
        (
            "NcFloat32",
            vec![json!(1), json!(-1.5)],
            vec![json!(1e300), json!("1")],
        ),
        (
            "NcFloat64",
            vec![json!(1), json!(1e300)],
            vec![json!(false)],
        ),
        ("NcString", vec![json!("")], vec![json!(1), json!([])]),
    ] {
        let property = property(Some(name), json!({}));
        // devices may or may not provide descriptors of primitive datatypes
        let descriptor: NcDatatypeDescriptor = serde_json::from_value(
            json!({ "description": null, "name": name, "type": 0, "constraints": null }),
        )
        .unwrap();
        for datatypes in [vec![], vec![descriptor]] {
            for value in &valid {
                accepts(&property, &datatypes, value.clone());
            }
            for value in &invalid {
                rejects(&property, &datatypes, value.clone());
            }
            assert_eq!(
                rejects(&property, &datatypes, json!(null)),
                "value must not be null"
            );
        }
    }
}

#[test]
fn nullable() {
    let constraints = string(json!(3), json!("[a-z]+"));
    let property = property(
        Some("NcString"),
        json!({ "isNullable": true, "constraints": constraints }),
    );
    accepts(&property, &[], json!(null));
    accepts(&property, &[], json!("abc"));
    rejects(&property, &[], json!("abcd"));
}

#[test]
fn any_type() {
    let any = property(None, json!({}));
    for value in [json!(1), json!("a"), json!({ "a": [] })] {
        accepts(&any, &[], value);
    }
    rejects(&any, &[], json!(null));

    let constrained = number(json!(0), json!(null), json!(null));
    let any = property(None, json!({ "constraints": constrained }));
    accepts(&any, &[], json!(1));
    rejects(&any, &[], json!("a"));

    let sequence = property(None, json!({ "isSequence": true }));
    accepts(&sequence, &[], json!([1, "a"]));
    assert_eq!(
        rejects(&sequence, &[], json!(1)),
        "value is 1, but has to be of type sequence<any>"
    );
}

#[test]
fn levels() {
    let range = |minimum: i32, maximum: i32| number(json!(minimum), json!(maximum), json!(null));
    let datatypes = [
        typedef("Base", "NcInt32", false, range(0, 100)),
        typedef("Unconstrained", "Base", false, json!(null)),
        typedef("Constrained", "Base", false, range(10, 90)),
    ];

    // level 0: constraints are inherited from the parent type unless there are others
    let unconstrained = property(Some("Unconstrained"), json!({}));
    accepts(&unconstrained, &datatypes, json!(100));
    assert_eq!(
        rejects(&unconstrained, &datatypes, json!(101)),
        "value is 101, but the maximum is 100"
    );
    let constrained = property(Some("Constrained"), json!({}));
    accepts(&constrained, &datatypes, json!(90));
    rejects(&constrained, &datatypes, json!(91));

    // level 1
    let property = property(Some("Constrained"), json!({ "constraints": range(20, 80) }));
    accepts(&property, &datatypes, json!(80));
    rejects(&property, &datatypes, json!(81));

    // level 2
    let runtime_constraints = [runtime(2, range(0, 0)), runtime(1, range(30, 70))];
    let check = |value| property.check_value(&json!(value), &runtime_constraints, &datatypes);
    check(70).unwrap();
    check(71).unwrap_err();
    // constraints of other properties are ignored
    let check = |value| property.check_value(&json!(value), &runtime_constraints[..1], &datatypes);
    check(80).unwrap();
    check(81).unwrap_err();
    // previous levels are overridden completely
    let runtime_constraints = [runtime(1, json!({ "defaultValue": null }))];
    let check = |value| property.check_value(&value, &runtime_constraints, &datatypes);
    check(json!(1000)).unwrap();
    // the type still matters
    check(json!("a")).unwrap_err();
}

#[test]
fn sequences() {
    let constraints = number(json!(0), json!(9), json!(null));
    let property = property(
        Some("NcInt32"),
        json!({ "isSequence": true, "constraints": constraints }),
    );
    accepts(&property, &[], json!([]));
    accepts(&property, &[], json!([0, 9]));
    let error = property
        .check_value(&json!([0, 9, 10]), &[], &[])
        .unwrap_err();
    assert_eq!(error.path, "[2]");
    assert_eq!(error.to_string(), "value[2] is 10, but the maximum is 9");
    assert_eq!(
        rejects(&property, &[], json!(1)),
        "value is 1, but has to be of type sequence<NcInt32>"
    );

    property.check_item(&json!(9), &[], &[]).unwrap();
    let error = property.check_item(&json!(10), &[], &[]).unwrap_err();
    assert_eq!(error.to_string(), "value is 10, but the maximum is 9");
}

#[test]
fn item_of_scalar() {
    let property = property(Some("NcInt32"), json!({}));
    property.check_item(&json!(1), &[], &[]).unwrap_err();
}

#[test]
fn sequence_datatypes() {
    let constraints = string(json!(3), json!(null));
    let datatypes = [typedef("Path", "NcString", true, constraints)];
    let path = property(Some("Path"), json!({}));
    accepts(&path, &datatypes, json!(["abc", "d"]));
    rejects(&path, &datatypes, json!("abc"));
    path.check_item(&json!("abc"), &[], &datatypes).unwrap();
    path.check_item(&json!("abcd"), &[], &datatypes)
        .unwrap_err();

    let paths = property(Some("Path"), json!({ "isSequence": true }));
    accepts(&paths, &datatypes, json!([["abc"], []]));
    assert_eq!(
        rejects(&paths, &datatypes, json!([[], ["abc", "abcd"]])),
        "value[1][1] has 4 characters, but the maximum is 3"
    );
}

#[test]
fn enums() {
    let datatypes = standard_datatypes();
    let property = property(Some("NcDeviceGenericState"), json!({}));
    accepts(&property, &datatypes, json!(5));
    assert_eq!(
        rejects(&property, &datatypes, json!(6)),
        "value is 6, which is not an item of NcDeviceGenericState"
    );
    assert_eq!(
        rejects(&property, &datatypes, json!("Unknown")),
        "value is \"Unknown\", but has to be of type NcDeviceGenericState"
    );
}

#[test]
fn structs() {
    let datatypes = standard_datatypes();
    let id = "8a7bb1c1-4a82-4fd9-a4fb-96f68f560831".parse().unwrap();
    let touchpoint = NcTouchpoint::nmos(NcTouchpointResourceNmosType::Receiver, id);
    let touchpoint = serde_json::to_value(touchpoint).unwrap();

    let property1 = property(Some("NcTouchpointNmos"), json!({ "isSequence": true }));
    accepts(&property1, &datatypes, json!([touchpoint]));
    // inherited fields are checked, too
    let mut invalid = touchpoint.clone();
    invalid["resource"]["resourceType"] = json!(1);
    assert_eq!(
        rejects(&property1, &datatypes, json!([touchpoint, invalid])),
        "value[1].resource.resourceType is 1, but has to be of type NcString"
    );
    invalid["resource"] = json!({ "id": id });
    assert_eq!(
        rejects(&property1, &datatypes, json!([invalid])),
        "value[0].resource has no field `resourceType`"
    );
    rejects(&property1, &datatypes, json!([1]));

    // values may be of a derived datatype
    let base = property(Some("NcTouchpoint"), json!({}));
    accepts(&base, &datatypes, touchpoint);

    let product = property(Some("NcProduct"), json!({}));
    let mut value = json!({ "name": "", "key": "", "revisionLevel": "", "brandName": null,
        "uuid": null, "description": null });
    accepts(&product, &datatypes, value.clone());
    value["key"] = json!(null);
    assert_eq!(
        rejects(&product, &datatypes, value),
        "value.key must not be null"
    );
}

/// The models are valid according to the descriptors of the datatypes they consist of.
#[test]
fn standard_models() {
    let datatypes = standard_datatypes();
    let class = property(Some("NcClassDescriptor"), json!({}));
    for model in models("classes").into_values() {
        accepts(&class, &datatypes, model);
    }
    for model in models("datatypes").into_values() {
        let name = match model["type"].as_u64().unwrap() {
            1 => "NcDatatypeDescriptorTypeDef",
            2 => "NcDatatypeDescriptorStruct",
            3 => "NcDatatypeDescriptorEnum",
            other => panic!("{other}"),
        };
        accepts(&property(Some(name), json!({})), &datatypes, model);
    }
}

#[test]
fn constraints_of_fields() {
    let datatypes: Vec<NcDatatypeDescriptor> = serde_json::from_value(json!([{
        "description": null, "name": "Level", "type": 2, "parentType": null, "constraints": null,
        "fields": [{
            "description": null, "name": "gain", "typeName": "NcFloat32", "isNullable": true,
            "isSequence": false, "constraints": number(json!(-10), json!(10), json!(null))
        }]
    }]))
    .unwrap();
    let property = property(Some("Level"), json!({}));
    accepts(&property, &datatypes, json!({ "gain": 10 }));
    accepts(&property, &datatypes, json!({ "gain": null }));
    assert_eq!(
        rejects(&property, &datatypes, json!({ "gain": 11 })),
        "value.gain is 11, but the maximum is 10"
    );
}

#[test]
fn incomplete_or_invalid_datatypes() {
    let property = property(Some("A"), json!({}));
    assert_eq!(
        rejects(&property, &[], json!(1)),
        "value can't be checked, because the datatype A is unknown"
    );
    let missing = [typedef("A", "B", false, json!(null))];
    assert_eq!(
        rejects(&property, &missing, json!(1)),
        "value can't be checked, because the datatype B is unknown"
    );

    let cyclic = [
        typedef("A", "B", false, json!(null)),
        typedef("B", "A", false, json!(null)),
    ];
    let error = property.check_value(&json!(1), &[], &cyclic).unwrap_err();
    assert!(matches!(error.violation, Violation::CyclicDatatype { .. }));

    let parent = |parent: &str| {
        serde_json::from_value::<NcDatatypeDescriptor>(json!({
            "description": null, "name": "A", "type": 2, "parentType": parent, "fields": [],
            "constraints": null
        }))
        .unwrap()
    };
    let error = property.check_value(&json!({}), &[], &[parent("A")]);
    let error = error.unwrap_err();
    assert!(matches!(error.violation, Violation::CyclicDatatype { .. }));
    let error = property.check_value(&json!({}), &[], &[parent("B")]);
    let error = error.unwrap_err();
    assert!(matches!(error.violation, Violation::UnknownDatatype { name } if name == "B"));
}

#[test]
fn parameters() {
    let parameter: NcParameterDescriptor = serde_json::from_value(json!({
        "description": null, "name": "level", "typeName": "NcInt16", "isNullable": false,
        "isSequence": false, "constraints": number(json!(0), json!(9), json!(null))
    }))
    .unwrap();
    parameter.check_value(&json!(9), &[]).unwrap();
    parameter.check_value(&json!(10), &[]).unwrap_err();
    parameter.check_value(&json!(null), &[]).unwrap_err();

    // arguments of the standard methods
    let datatypes = standard_datatypes();
    let class: NcClassDescriptor =
        serde_json::from_value(models("classes")["1.1"].clone()).unwrap();
    let find_by_class = &class.methods[3];
    assert_eq!(find_by_class.name, "FindMembersByClassId");
    let class_id = &find_by_class.parameters[0];
    class_id.check_value(&json!([1, 2]), &datatypes).unwrap();
    class_id.check_value(&json!("1.2"), &datatypes).unwrap_err();
}

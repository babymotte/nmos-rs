//! Access to the class and datatype models published by AMWA, and comparison of types with them.
//!
//! The test target has to define the directory of the models as `crate::MODELS`.

use crate::spec::round_trip_unchecked;
use nmos_rs::ms_05_02::v1_0::*;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Debug,
    fs,
    path::PathBuf,
};

/// The models published by AMWA by file name.
pub fn models(kind: &str) -> BTreeMap<String, Value> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(crate::MODELS)
        .join(kind);
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let contents = fs::read_to_string(&path).unwrap();
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            (name, serde_json::from_str(&contents).unwrap())
        })
        .collect()
}

pub fn class(id: &NcClassId) -> NcClassDescriptor {
    serde_json::from_value(models("classes")[&id.to_string()].clone()).unwrap()
}

pub fn datatype(name: &str) -> NcDatatypeDescriptor {
    serde_json::from_value(models("datatypes")[name].clone()).unwrap()
}

/// The names of all fields of a struct, including inherited ones.
pub fn fields(name: &str) -> BTreeSet<String> {
    let NcDatatypeDetails::Struct {
        fields: own,
        parent_type,
    } = datatype(name).details
    else {
        panic!("{name} is not a struct");
    };
    let mut names: BTreeSet<_> = own.into_iter().map(|field| field.name).collect();
    if let Some(parent) = parent_type {
        names.extend(fields(&parent));
    }
    names
}

pub fn keys(value: &Value) -> BTreeSet<String> {
    value.as_object().unwrap().keys().cloned().collect()
}

pub fn with(mut value: Value, name: &str, attribute: Value) -> Value {
    value[name] = attribute;
    value
}

pub fn without(mut value: Value, name: &str) -> Value {
    value.as_object_mut().unwrap().remove(name).unwrap();
    value
}

pub fn rejects<T: DeserializeOwned + Debug>(value: Value) -> String {
    serde_json::from_value::<T>(value).unwrap_err().to_string()
}

/// Compares constants with the properties of a class, given in the same order.
macro_rules! check_properties {
    ($class:ident: $($constant:ident,)*) => {
        let expected: Vec<_> = $crate::models::class(&$class::CLASS_ID)
            .properties
            .into_iter()
            .map(|property| (property.name.to_lowercase(), property.id))
            .collect();
        let actual: Vec<(String, nmos_rs::ms_05_02::v1_0::NcPropertyId)> = vec![$((
            stringify!($constant).replace('_', "").to_lowercase(),
            $class::properties::$constant,
        ),)*];
        assert_eq!(actual, expected);
    };
}

pub(crate) use check_properties;

/// Compares the method with the model and returns its name.
#[track_caller]
pub fn check_method<M: Method + PartialEq + Debug>(
    class_id: NcClassId,
    result_datatype: &str,
    arguments: Value,
) -> String {
    let method = class(&class_id)
        .methods
        .into_iter()
        .find(|method| method.id == M::ID)
        .unwrap();
    let parameters: BTreeSet<_> = method.parameters.into_iter().map(|p| p.name).collect();
    assert_eq!(keys(&arguments), parameters);
    round_trip_unchecked::<M>(arguments.clone());
    for name in parameters {
        rejects::<M>(without(arguments.clone(), &name));
    }
    assert_eq!(method.result_datatype, result_datatype);
    let type_name = std::any::type_name::<M>().rsplit("::").next().unwrap();
    assert_eq!(method.name, type_name);
    method.name
}

/// Checks that a type has the same fields as the model.
#[track_caller]
pub fn check_struct<T: Serialize + DeserializeOwned + PartialEq + Debug>(
    name: &str,
    json: Value,
) -> T {
    assert_eq!(keys(&json), fields(name), "{name}");
    for field in keys(&json) {
        // see the module documentation
        if field != "isDeprecated" {
            rejects::<T>(without(json.clone(), &field));
        }
    }
    round_trip_unchecked::<T>(with(json.clone(), "x-vendor", json!(1)));
    round_trip_unchecked(json).0
}

/// Compares an enum with the model.
#[track_caller]
pub fn check_enum<
    T: From<u16> + Into<u16> + Copy + Serialize + DeserializeOwned + PartialEq + Debug,
>(
    name: &str,
) {
    let NcDatatypeDetails::Enum { items } = datatype(name).details else {
        panic!("{name} is not an enum");
    };
    for value in 0..=u16::MAX {
        let actual = T::from(value);
        assert_eq!(actual.into(), value);
        match items.iter().find(|item| item.value == value) {
            Some(item) => assert_eq!(format!("{actual:?}"), item.name),
            None => assert_eq!(format!("{actual:?}"), format!("Other({value})")),
        }
    }
    round_trip_unchecked::<T>(json!(items[0].value));
    round_trip_unchecked::<T>(json!(65535));
    rejects::<T>(json!(65536));
    rejects::<T>(json!("0"));
}

/// Removes all descriptions, which are not normative, and makes sure that there are any.
fn remove_descriptions(value: &mut Value) {
    match value {
        Value::Object(object) => {
            if let Some(description) = object.remove("description") {
                assert!(!description.as_str().unwrap().is_empty());
            }
            object.values_mut().for_each(remove_descriptions);
        }
        Value::Array(items) => items.iter_mut().for_each(remove_descriptions),
        _ => {}
    }
}

/// Compares descriptors with the models of the given names, apart from the descriptions.
#[track_caller]
fn check_descriptors<T: Serialize + DeserializeOwned + PartialEq + Debug>(
    kind: &str,
    names: &[&str],
    descriptors: Vec<(String, T)>,
) {
    let mut models = models(kind);
    models.retain(|name, _| names.is_empty() || names.contains(&name.as_str()));
    assert!(names.is_empty() || names.len() == models.len());
    assert_eq!(descriptors.len(), models.len());
    for (name, descriptor) in descriptors {
        let mut actual = serde_json::to_value(&descriptor).unwrap();
        round_trip_unchecked::<T>(actual.clone());
        let mut expected = models.remove(&name).unwrap();
        remove_descriptions(&mut actual);
        remove_descriptions(&mut expected);
        assert_eq!(actual, expected, "{name}");
    }
}

/// Compares class descriptors with the models of the given IDs, or with all if there are none.
#[track_caller]
pub fn check_class_descriptors(ids: &[&str], classes: Vec<NcClassDescriptor>) {
    let classes = classes.into_iter().map(|c| (c.class_id.to_string(), c));
    check_descriptors("classes", ids, classes.collect());
}

/// Compares datatype descriptors with the models of the given names, or with all if there are none.
#[track_caller]
pub fn check_datatype_descriptors(names: &[&str], datatypes: Vec<NcDatatypeDescriptor>) {
    let datatypes = datatypes.into_iter().map(|d| (d.name.clone(), d));
    check_descriptors("datatypes", names, datatypes.collect());
}

/// Checks that all classes and datatypes being referred to are included, along with the standard
/// ones, and that there are no duplicates.
#[track_caller]
pub fn check_references(
    mut classes: Vec<NcClassDescriptor>,
    mut datatypes: Vec<NcDatatypeDescriptor>,
) {
    classes.extend(class_descriptors());
    datatypes.extend(datatype_descriptors());
    let names: BTreeSet<_> = datatypes.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names.len(), datatypes.len());
    let ids: BTreeSet<_> = classes.iter().map(|c| &c.class_id).collect();
    assert_eq!(ids.len(), classes.len());

    let mut used = BTreeSet::new();
    for class in &classes {
        class.with_inherited(&classes).unwrap();
        used.extend(class.properties.iter().flat_map(|p| p.type_name.as_deref()));
        for method in &class.methods {
            used.insert(&method.result_datatype);
            used.extend(
                method
                    .parameters
                    .iter()
                    .flat_map(|p| p.type_name.as_deref()),
            );
        }
        used.extend(class.events.iter().map(|e| e.event_datatype.as_str()));
    }
    for datatype in &datatypes {
        datatype.with_inherited(&datatypes).unwrap();
        match &datatype.details {
            NcDatatypeDetails::Typedef { parent_type, .. } => {
                used.insert(parent_type);
            }
            NcDatatypeDetails::Struct { fields, .. } => {
                used.extend(fields.iter().flat_map(|f| f.type_name.as_deref()));
            }
            _ => {}
        }
    }
    assert_eq!(used.difference(&names).count(), 0);
}

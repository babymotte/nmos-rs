use super::present;
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};
use std::collections::BTreeMap;

/// The constraints on transport parameters, with one element for each leg.
///
/// Maps the name of each supported transport parameter to its constraint, which is empty if there
/// are no restrictions beyond those of the specification.
pub type Constraints = Vec<BTreeMap<String, Constraint>>;

/// The constraint on a single transport parameter.
///
/// If the specification permits `auto` for a parameter, it is always supported regardless of the
/// constraint.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constraint {
    /// Inclusive maximum
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub maximum: Option<Number>,
    /// Inclusive minimum
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub minimum: Option<Number>,
    /// Permitted values, i.e. strings, numbers, booleans or `null`. Must not be empty if present
    #[serde(
        default,
        rename = "enum",
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub enumeration: Option<Vec<Value>>,
    /// Regular expression which has to be satisfied
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub pattern: Option<String>,
    /// Human readable description of the constraint
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
}

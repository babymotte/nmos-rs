//! Tests the IS-14 types against the JSON schemas, examples and models published by AMWA.

#[allow(dead_code)] // not everything is needed here
#[path = "../common/mod.rs"]
mod spec;

#[allow(dead_code, unused_imports, unused_macros)] // not everything is needed here
#[path = "../common/models.rs"]
mod models;

mod v1_0;

/// The directory of the models.
const MODELS: &str = "tests/data/control-feature-sets/device-configuration/models";

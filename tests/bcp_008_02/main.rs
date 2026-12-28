//! Tests the BCP-008-02 types against the models published by AMWA.

#[allow(dead_code)] // not everything is needed here
#[path = "../common/mod.rs"]
mod spec;

#[allow(dead_code)] // not everything is needed here
#[path = "../common/models.rs"]
mod models;

mod v1_0;

/// The directory of the models.
const MODELS: &str = "tests/data/control-feature-sets/monitoring/models";

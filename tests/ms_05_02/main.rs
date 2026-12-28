//! Tests the MS-05-02 types against the models published by AMWA.

#[allow(dead_code)] // not everything is needed here
#[path = "../common/mod.rs"]
mod spec;

#[allow(dead_code)] // not everything is needed here
#[path = "../common/models.rs"]
mod models;

#[cfg(feature = "constraint-check")]
mod check;
mod v1_0;

/// The directory of the models.
const MODELS: &str = "tests/data/ms-05-02/v1.0/models";

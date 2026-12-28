//! Tests the IS-05 types against the JSON schemas and examples published by AMWA.

#[macro_use]
mod common;

#[cfg(feature = "constraint-check")]
mod constraint_check;
mod v1_0;
mod v1_1;
mod v1_2;

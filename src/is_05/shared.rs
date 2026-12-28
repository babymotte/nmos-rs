//! Types which are identical in several versions of the specification.
//!
//! This module is private. Each version re-exports the types that apply to it.

mod activation;
mod base;
mod bulk;
#[cfg(feature = "constraint-check")]
mod check;
mod constraints;
mod params;
mod receiver;
mod sender;

pub use activation::*;
pub use base::*;
pub use bulk::*;
#[cfg(feature = "constraint-check")]
pub use check::*;
pub use constraints::*;
pub use params::*;
pub use receiver::*;
pub use sender::*;

pub(crate) use crate::common::present;

use serde::{Serialize, de::DeserializeOwned};

/// Converts transport parameters by means of their JSON representation.
pub(crate) fn convert<P: Serialize, Q: DeserializeOwned>(
    params: &[P],
) -> Result<Vec<Q>, serde_json::Error> {
    serde_json::from_value(serde_json::to_value(params)?)
}

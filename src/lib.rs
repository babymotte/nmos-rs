#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod common;

#[cfg(feature = "is-04")]
pub mod is_04;

#[cfg(feature = "is-05")]
pub mod is_05;

#[cfg(feature = "is-08")]
pub mod is_08;

pub use serde_json;
pub use uuid;

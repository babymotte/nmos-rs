#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "bcp-002-01")]
pub mod bcp_002_01;

#[cfg(feature = "bcp-002-02")]
pub mod bcp_002_02;

#[cfg(feature = "bcp-004-01")]
pub mod bcp_004_01;

pub mod common;

#[cfg(feature = "is-04")]
pub mod is_04;

#[cfg(feature = "is-05")]
pub mod is_05;

#[cfg(feature = "is-08")]
pub mod is_08;

#[cfg(feature = "is-09")]
pub mod is_09;

#[cfg(feature = "is-12")]
pub mod is_12;

#[cfg(feature = "ms-05-02")]
pub mod ms_05_02;

pub use serde_json;
pub use uuid;

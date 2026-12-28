#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "bcp-002-01")]
pub mod bcp_002_01;

#[cfg(feature = "bcp-002-02")]
pub mod bcp_002_02;

#[cfg(feature = "bcp-004-01")]
pub mod bcp_004_01;

#[cfg(any(feature = "bcp-008-01", feature = "bcp-008-02"))]
mod bcp_008;

#[cfg(feature = "bcp-008-01")]
pub mod bcp_008_01;

#[cfg(feature = "bcp-008-02")]
pub mod bcp_008_02;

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

#[cfg(feature = "is-13")]
pub mod is_13;

#[cfg(feature = "is-14")]
pub mod is_14;

#[cfg(feature = "ms-05-02")]
pub mod ms_05_02;

pub use serde_json;
pub use uuid;

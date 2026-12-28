//! AMWA BCP-002-02: NMOS Asset Distinguishing Information
//!
//! Nodes and devices use tags to provide their manufacturer, product name and serial number, as well
//! as the function of a device, so users can tell them apart:
//!
//! ```
//! use nmos_rs::{bcp_002_02::v1_0::AssetInfo, common::Tags};
//!
//! // e.g. the attribute `tags` of an IS-04 device
//! let mut tags = Tags::new();
//! AssetInfo::new("Acme", "Widget Pro", "XYZ123-456789")
//!     .with_function("Decoder")
//!     .insert_into(&mut tags);
//! assert_eq!(tags["urn:x-nmos:tag:asset:product/v1.0"], ["Widget Pro"]);
//!
//! let info = AssetInfo::from_tags(&tags);
//! assert_eq!(info.manufacturer.as_deref(), Some("Acme"));
//! assert_eq!(info.functions, ["Decoder"]);
//! ```

pub mod v1_0;

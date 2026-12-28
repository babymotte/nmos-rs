//! AMWA BCP-002-01: Natural Grouping of NMOS Resources
//!
//! Nodes use a tag to indicate which of their senders and receivers belong together, and which role
//! each of them has within the group. For example, a camera may have a group with the roles `Video`,
//! `Audio 1` and `Audio 2`.
//!
//! Group names are only unique within a device or node, so use [`v1_0::GroupHint::group_id`] for
//! finding the members of a group:
//!
//! ```
//! use nmos_rs::{bcp_002_01::v1_0::{GroupId, natural_group}, common::Tags, uuid::Uuid};
//! use std::collections::BTreeMap;
//!
//! let tags = |hint: &str| {
//!     Tags::from([("urn:x-nmos:tag:grouphint/v1.0".to_owned(), vec![hint.to_owned()])])
//! };
//! let node_id = Uuid::from_u128(1);
//! let device_id = Uuid::from_u128(2);
//! // e.g. the attributes `device_id` and `tags` of IS-04 senders
//! let senders = [
//!     (device_id, tags("Camera:Video")),
//!     (device_id, tags("Camera:Audio 1")),
//!     (Uuid::from_u128(3), tags("Camera:Video")),
//! ];
//!
//! let mut groups: BTreeMap<GroupId, Vec<String>> = BTreeMap::new();
//! for (device_id, tags) in &senders {
//!     if let Some(hint) = natural_group(tags)? {
//!         let roles = groups.entry(hint.group_id(*device_id, node_id)).or_default();
//!         roles.push(hint.role().to_owned());
//!     }
//! }
//!
//! let camera = GroupId::Device { device_id, name: "Camera".to_owned() };
//! assert_eq!(groups[&camera], ["Video", "Audio 1"]);
//! assert_eq!(groups.len(), 2);
//! # Ok::<(), nmos_rs::common::ParseError>(())
//! ```

pub mod v1_0;

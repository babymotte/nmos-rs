//! AMWA IS-13: Annotation
//!
//! The Annotation API allows controllers to change the label, description and tags of a node and its
//! devices, sources, flows, senders and receivers. Nodes advertise it as a service of the type
//! [`SERVICE_TYPE`](v1_0::SERVICE_TYPE) in IS-04.
//!
//! ```
//! use nmos_rs::is_13::v1_0::{Annotations, Resource, ResourcePatch, is_read_only_tag};
//!
//! // a controller creates the body of `PATCH /node/self`
//! let patch = ResourcePatch::default()
//!     .with_label("Stage left")
//!     .with_tag("urn:x-nmos:tag:user:studio", ["HQ2"])
//!     .with_tag_reset("urn:x-nmos:tag:user:location");
//! let body = serde_json::to_string(&patch)?;
//! # assert_eq!(body, concat!(
//! #     r#"{"label":"Stage left","tags":{"urn:x-nmos:tag:user:location":null,"#,
//! #     r#""urn:x-nmos:tag:user:studio":["HQ2"]}}"#
//! # ));
//!
//! // the node applies it
//! let mut node: Resource = serde_json::from_str(r#"{
//!     "id": "3b8be755-08ff-452b-b217-c9151eb21193",
//!     "version": "1441700172:318426300",
//!     "label": "host1",
//!     "description": "host1",
//!     "tags": { "urn:x-nmos:tag:user:location": ["London"] }
//! }"#)?;
//! let defaults = Annotations { label: "host1".to_owned(), ..Annotations::default() };
//! let patch: ResourcePatch = serde_json::from_str(&body)?;
//! patch.apply_to(&mut node.core, &defaults, is_read_only_tag).unwrap();
//! node.core.version = "1441700200:0".parse().unwrap();
//!
//! // this is the response
//! assert_eq!(node.core.label, "Stage left");
//! assert_eq!(node.core.description, "host1");
//! assert_eq!(node.core.tags.len(), 1);
//! assert_eq!(node.core.tags["urn:x-nmos:tag:user:studio"], ["HQ2"]);
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! The attributes of a resource are the same as in IS-04, including its version. Since v1.1 of
//! IS-04, its resources have a `core` of the same type, so patches can be applied to them directly.
//!
//! # Leniency
//!
//! Attributes required by the JSON schemas must be present, and unknown attributes of a
//! [`ResourcePatch`](v1_0::ResourcePatch) are rejected. Unknown attributes of a
//! [`Resource`](v1_0::Resource) are available as `extensions`. The following constraints are *not*
//! enforced:
//!
//! * UUIDs are not checked for their version and variant
//! * lists of resources may contain duplicates
//! * the code of an error response may be outside of the permitted range

pub mod v1_0;

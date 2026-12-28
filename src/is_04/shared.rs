//! Types which are identical in several versions of the specification, and macros for those which
//! only differ in the types they refer to.
//!
//! This module is private. Each version re-exports the types that apply to it.

mod error;
mod flow;
mod node;
mod resource;
mod source;
mod subscription;
mod values;

pub(crate) mod before_v1_3;
pub(crate) mod node_api;
pub(crate) mod query_api;
pub(crate) mod registration_api;

pub use error::*;
pub use flow::*;
pub use node::*;
pub use resource::*;
pub use source::*;
pub use subscription::*;
pub use values::*;

pub(crate) use flow::{define_flow, is_linear_pcm};
pub(crate) use query_api::ResourcePath;
pub(crate) use resource::{ResourceType, define_resource};
pub(crate) use source::define_source;

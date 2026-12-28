//! AMWA MS-05-02 v1.0, see <https://specs.amwa.tv/ms-05-02/branches/v1.0.x>

#[cfg(feature = "constraint-check")]
mod check;
pub mod classes;
mod constraints;
mod datatypes;
mod descriptor;
mod device;
mod event;
mod id;
mod method;
pub(crate) mod model;
mod touchpoint;

#[cfg(feature = "constraint-check")]
pub use check::{ConstraintError, Violation};
pub use classes::class_descriptors;
pub use constraints::*;
pub use datatypes::*;
pub use descriptor::*;
pub use device::*;
pub use event::*;
pub use id::*;
pub use method::*;
pub use touchpoint::*;

#[doc(inline)]
pub use uuid::Uuid as NcUuid;

/// Programmatically significant name, consisting of alphanumerics and underscores.
pub type NcName = String;

/// Uniform resource identifier.
pub type NcUri = String;

/// Regular expression.
pub type NcRegex = String;

/// Semantic version, formatted as `v<major>.<minor>.<patch>`.
pub type NcVersionCode = String;

/// The roles of an object and the blocks containing it, starting with the outermost one.
pub type NcRolePath = Vec<String>;

/// Time interval in nanoseconds.
pub type NcTimeInterval = i64;

/// 24 bit organization ID: an IEEE public Company ID (CID) or Organizationally Unique Identifier
/// (OUI).
pub type NcOrganizationId = i32;

/// The version of the framework implemented by this module, see
/// [`NC_VERSION`](classes::nc_device_manager::properties::NC_VERSION).
pub const NC_VERSION: &str = "v1.0.0";

//! AMWA IS-12: NMOS Control Protocol
//!
//! Controllers and devices exchange [messages](v1_0::Message) via WebSocket in order to access the
//! objects defined by MS-05-02, see the [`ms_05_02`](crate::ms_05_02) module. The URL is advertised
//! by the control `urn:x-nmos:control:ncp/v1.0` of an IS-04 device.
//!
//! ```
//! use nmos_rs::is_12::v1_0::{Command, Message};
//! use nmos_rs::ms_05_02::v1_0::{NcBlockMemberDescriptor, classes::nc_block};
//!
//! // a controller asks for the members of the root block
//! let method = nc_block::GetMemberDescriptors { recurse: true };
//! let request = Message::command([Command::new(1, nc_block::ROOT_OID, &method)?]);
//! assert_eq!(
//!     serde_json::to_string(&request)?,
//!     r#"{"messageType":0,"commands":[{"handle":1,"oid":1,"#.to_owned()
//!         + r#""methodId":{"level":2,"index":1},"arguments":{"recurse":true}}]}"#
//! );
//!
//! // the response of the device
//! let response = r#"{
//!     "messageType": 1,
//!     "responses": [{ "handle": 1, "result": { "status": 200, "value": [] } }]
//! }"#;
//! if let Message::CommandResponse { responses, .. } = serde_json::from_str(response)? {
//!     for response in responses {
//!         assert_eq!(response.handle, 1);
//!         let members = response.result_of::<nc_block::GetMemberDescriptors>().unwrap();
//!         assert_eq!(members, []);
//!     }
//! }
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! # Leniency
//!
//! Attributes required by the JSON schemas must be present. Additional ones are available as
//! `extensions`, except for those of IDs, which are ignored. The following constraints are *not*
//! enforced:
//!
//! * handles, object IDs, levels and indices may be zero
//! * the arguments of a command and the value of a response don't have to match the method
//! * handles don't have to be unique
//!
//! A message containing an invalid command can't be deserialized at all. Devices should respond with
//! an [error message](v1_0::Message::error) in this case.

pub mod v1_0;

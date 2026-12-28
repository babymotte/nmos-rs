# nmos-rs

Rust types for the [AMWA NMOS specifications](https://specs.amwa.tv/nmos/), with
[serde](https://serde.rs) support for their JSON representation.

This crate contains data types only. It does not implement any HTTP, WebSocket or DNS-SD
functionality.

## Supported specifications

Each specification has its own cargo feature and module, with a submodule for each API version.

| Specification                                                                    | Feature                | Modules                                                    |
|----------------------------------------------------------------------------------|------------------------|------------------------------------------------------------|
| [IS-04 Discovery & Registration](https://specs.amwa.tv/is-04/)                   | `is-04` (default)      | `is_04::v1_0`, `is_04::v1_1`, `is_04::v1_2`, `is_04::v1_3` |
| [IS-05 Device Connection Management](https://specs.amwa.tv/is-05/)               | `is-05` (default)      | `is_05::v1_0`, `is_05::v1_1`, `is_05::v1_2`                |
| [IS-08 Audio Channel Mapping](https://specs.amwa.tv/is-08/)                      | `is-08` (default)      | `is_08::v1_0`                                              |
| [IS-09 System Parameters](https://specs.amwa.tv/is-09/)                          | `is-09` (default)      | `is_09::v1_0`                                              |
| [IS-12 NMOS Control Protocol](https://specs.amwa.tv/is-12/)                      | `is-12` (default)      | `is_12::v1_0`                                              |
| [IS-13 Annotation](https://specs.amwa.tv/is-13/)                                 | `is-13` (default)      | `is_13::v1_0`                                              |
| [IS-14 Device Configuration](https://specs.amwa.tv/is-14/)                       | `is-14` (default)      | `is_14::v1_0`                                              |
| [BCP-002-01 Natural Grouping](https://specs.amwa.tv/bcp-002-01/)                 | `bcp-002-01` (default) | `bcp_002_01::v1_0`                                         |
| [BCP-002-02 Asset Distinguishing Information](https://specs.amwa.tv/bcp-002-02/) | `bcp-002-02` (default) | `bcp_002_02::v1_0`                                         |
| [BCP-004-01 Receiver Capabilities](https://specs.amwa.tv/bcp-004-01/)            | `bcp-004-01` (default) | `bcp_004_01::v1_0`                                         |
| [BCP-008-01 Receiver Status Monitoring](https://specs.amwa.tv/bcp-008-01/)       | `bcp-008-01` (default) | `bcp_008_01::v1_0`                                         |
| [BCP-008-02 Sender Status Monitoring](https://specs.amwa.tv/bcp-008-02/)         | `bcp-008-02` (default) | `bcp_008_02::v1_0`                                         |
| [MS-05-02 NMOS Control Framework](https://specs.amwa.tv/ms-05-02/)               | `ms-05-02` (default)   | `ms_05_02::v1_0`                                           |

The optional feature `constraint-check` adds methods for checking IS-05 requests against the
constraints of a sender or receiver:

```rust
# #[cfg(feature = "constraint-check")]
# fn main() -> Result<(), serde_json::Error> {
use nmos_rs::is_05::v1_1::{Constraints, ReceiverPatch};

let constraints: Constraints = serde_json::from_str(
    r#"[{ "destination_port": { "minimum": 5000, "maximum": 49150 } }]"#,
)?;
let patch: ReceiverPatch = serde_json::from_str(
    r#"{ "transport_params": [{ "destination_port": 80 }] }"#,
)?;

assert_eq!(
    patch.check_constraints(&constraints).unwrap_err().to_string(),
    "leg 0: `destination_port` is 80, but the minimum is 5000"
);
# Ok(())
# }
# #[cfg(not(feature = "constraint-check"))]
# fn main() {}
```

It also adds methods for checking whether a value may be assigned to a property of an MS-05-02
object, see the documentation of the `ms_05_02` module.

IS-08 requests can be checked against the restrictions of the inputs and outputs by means of
`MapActivationRequest::check_constraints`, which doesn't need an additional feature.

With BCP-004-01, `Receiver::check_compatibility` tells whether a receiver accepts the stream of a
sender, see the documentation of the `bcp_004_01` module.

IS-12 messages access the objects of the control framework, which is why `is-12` enables `ms-05-02`.
The methods of the standard classes are types, so commands and responses can be created and
evaluated in a type-safe way, see the documentation of the `is_12` module. BCP-008-01 and BCP-008-02
add the classes for monitoring receivers and senders. IS-14 provides access to the same objects via
HTTP, including backup and restoration.

With IS-13, `ResourcePatch::apply_to` applies a request for changing the label, description or tags
of a resource, including resets to default values, see the documentation of the `is_13` module.

The descriptors of all standard classes and datatypes, which have to be provided by the class
manager of a device, are included as well, see the documentation of the `ms_05_02` module.

Types shared between specifications are in the `common` module, which is always available.

## Example

```rust
# #[cfg(feature = "is-04")]
# fn main() -> Result<(), serde_json::Error> {
use nmos_rs::is_04::v1_3::{Flow, FlowDetails};

let flow: Flow = serde_json::from_str(r#"{
    "id": "b3bb5be7-9fe9-4324-a5bb-4c70e1084449",
    "version": "1441704616:587121295",
    "label": "Stage left",
    "description": "",
    "tags": {},
    "source_id": "2aa143ac-0ab7-4d75-bc32-5c00c13d186f",
    "device_id": "169feb2c-3fae-42a5-ae2e-f6f8cbce29cf",
    "parents": [],
    "format": "urn:x-nmos:format:audio",
    "media_type": "audio/L24",
    "sample_rate": { "numerator": 48000 },
    "bit_depth": 24
}"#)?;

assert_eq!(flow.core.label, "Stage left");
if let FlowDetails::RawAudio(audio) = &flow.details {
    assert_eq!(audio.sample_rate.numerator, 48000);
}
# Ok(())
# }
# #[cfg(not(feature = "is-04"))]
# fn main() {}
```

## Tests

`tests/data` contains the JSON schemas and examples published by AMWA (Apache License 2.0, see the
`LICENSE` and `NOTICE` files in there), taken from the `v1.x.x` branches of the respective
repository, or from `main` in case of the NMOS Parameter Registers and Control Feature Sets. The
examples of IS-12 are extracted from its documentation, and MS-05-02 and BCP-008 have models of
their classes and datatypes instead of schemas and examples. The tests verify that the examples
survive a round trip through the types of this crate, and that the output conforms to the schemas or
models.

## License

Licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/babymotte/nmos-rs/blob/main/LICENSE-APACHE))
* MIT license ([LICENSE-MIT](https://github.com/babymotte/nmos-rs/blob/main/LICENSE-MIT))

at your option. The files in `tests/data` are published by AMWA under the Apache License 2.0 only.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the
work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.

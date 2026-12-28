use crate::spec::Spec;
use nmos_rs::is_08::v1_0::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const SPEC: Spec = Spec("is-08/v1.0");

fn channels(count: usize) -> Value {
    json!(vec![json!({ "label": "" }); count])
}

/// The device used by the specification to illustrate the constraints: a MADI input with 64
/// channels and two outputs with 8 channels each. Also has an unrestricted input with 2 channels.
fn io(reordering: bool, block_size: u32, routable_inputs: Value) -> Io {
    let properties = json!({ "name": "", "description": "" });
    let input = |channel_count, reordering, block_size| {
        json!({
            "properties": properties,
            "parent": { "id": null, "type": null },
            "channels": channels(channel_count),
            "caps": { "reordering": reordering, "block_size": block_size }
        })
    };
    let output = json!({
        "properties": properties,
        "source_id": null,
        "channels": channels(8),
        "caps": { "routable_inputs": routable_inputs }
    });
    SPEC.round_trip(
        "io-response-schema",
        json!({
            "inputs": { "madi": input(64, reordering, block_size), "aes": input(2, true, 1) },
            "outputs": { "a": output, "b": output }
        }),
    )
}

/// The sources of consecutive output channels, starting from the first one.
fn madi<const N: usize>(sources: [Option<u32>; N]) -> BTreeMap<u32, MapEntry> {
    let entry = |source: Option<u32>| match source {
        Some(channel) => MapEntry::routed("madi", channel),
        None => MapEntry::unrouted(),
    };
    (0..).zip(sources.map(entry)).collect()
}

fn check(io: &Io, active: &MapEntries, action: MapEntries) -> Result<(), ConstraintError> {
    MapActivationRequest::new(ActivationRequest::immediate(), action).check_constraints(io, active)
}

fn single(output: &str, channel: u32, entry: MapEntry) -> MapEntries {
    MapEntries::from([(output.to_owned(), BTreeMap::from([(channel, entry)]))])
}

/// The diagrams in the section "Input Constraints" of the specification.
#[test]
fn diagrams() {
    let consecutive = |start: u32| madi::<8>(std::array::from_fn(|i| Some(start + i as u32)));
    let s = Some;
    let block_1 = [(false, 1), (true, 1)];
    let block_8 = [(false, 8), (true, 8)];

    // name, mappings of both outputs, supported combinations of `reordering` and `block_size`
    let diagrams = [
        (
            "no-reordering",
            consecutive(0),
            consecutive(8),
            [block_1, block_8].concat(),
        ),
        (
            "gaps",
            madi([s(0), s(1), s(2), None, s(3), s(4), s(5), s(6)]),
            madi([s(8), s(9), s(10), s(11), s(12), s(14), s(15), s(16)]),
            vec![(true, 1)],
        ),
        (
            "switching",
            madi([s(0), s(1), s(2), s(3), s(5), s(4), s(6), None]),
            madi([s(16), s(9), s(10), s(11), s(12), s(13), s(14), s(15)]),
            vec![(true, 1)],
        ),
        (
            "input-gap",
            madi([s(0), s(1), s(2), s(3), s(4), s(5), s(6), None]),
            consecutive(9),
            block_1.to_vec(),
        ),
        (
            "crossover",
            consecutive(0),
            consecutive(5),
            block_1.to_vec(),
        ),
        (
            "block-crossover",
            consecutive(8),
            consecutive(0),
            [block_1, block_8].concat(),
        ),
        (
            // not a diagram, but the caption of one: "Re-ordering is allowed in blocks"
            "reordering within a block",
            madi([s(0), s(1), s(2), s(3), s(5), s(4), s(6), s(7)]),
            consecutive(8),
            vec![(true, 1), (true, 8)],
        ),
    ];

    for (name, a, b, supported) in diagrams {
        let action = MapEntries::from([("a".to_owned(), a), ("b".to_owned(), b)]);
        for (reordering, block_size) in [block_1, block_8].concat() {
            let io = io(reordering, block_size, json!(null));
            let result = check(&io, &MapEntries::new(), action.clone());
            assert_eq!(
                result.is_ok(),
                supported.contains(&(reordering, block_size)),
                "{name}, reordering: {reordering}, block size: {block_size}: {result:?}"
            );
        }
    }
}

#[test]
fn unknown_ids_and_channels() {
    let io = io(true, 1, json!(null));
    let error = |action| {
        check(&io, &MapEntries::new(), action)
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        error(single("c", 0, MapEntry::unrouted())),
        r#"output "c" does not exist"#
    );
    assert_eq!(
        error(single("a", 8, MapEntry::unrouted())),
        r#"output "a" does not have a channel 8"#
    );
    assert_eq!(
        error(single("a", 0, MapEntry::routed("x", 0))),
        r#"input "x" does not exist"#
    );
    assert_eq!(
        error(single("a", 0, MapEntry::routed("aes", 2))),
        r#"input "aes" does not have a channel 2"#
    );
    let last = single("a", 7, MapEntry::routed("aes", 1));
    assert_eq!(check(&io, &MapEntries::new(), last), Ok(()));
}

#[test]
fn routable_inputs() {
    let aes = || single("a", 1, MapEntry::routed("aes", 0));
    let madi = || single("a", 1, MapEntry::routed("madi", 0));
    let unrouted = || single("a", 1, MapEntry::unrouted());
    let active = MapEntries::new();

    let io_aes = io(true, 1, json!(["aes"]));
    assert_eq!(check(&io_aes, &active, aes()), Ok(()));
    let error = check(&io_aes, &active, madi()).unwrap_err();
    assert_eq!(
        error.to_string(),
        r#"output "a", channel 1: input "madi" can't be routed to this output"#
    );
    let error = check(&io_aes, &active, unrouted()).unwrap_err();
    assert_eq!(
        error.to_string(),
        r#"output "a", channel 1: channels of this output can't be unrouted"#
    );

    let io_aes_or_unrouted = io(true, 1, json!(["aes", null]));
    assert_eq!(check(&io_aes_or_unrouted, &active, aes()), Ok(()));
    assert_eq!(check(&io_aes_or_unrouted, &active, unrouted()), Ok(()));
    assert!(check(&io_aes_or_unrouted, &active, madi()).is_err());

    let io_none = io(true, 1, json!([]));
    assert!(check(&io_none, &active, aes()).is_err());
    assert!(check(&io_none, &active, unrouted()).is_err());
}

/// The constraints apply to the mapping after the change, rather than to the change itself.
#[test]
fn changes_are_applied_to_the_active_map() {
    let io = io(false, 2, json!(null));
    let active = MapEntries::from([
        ("a".to_owned(), madi([Some(0), Some(1), None, None])),
        // violates the constraints, but is not affected by any of the changes
        ("b".to_owned(), madi([Some(1)])),
    ]);

    // on its own this would be an incomplete block
    let same = single("a", 1, MapEntry::routed("madi", 1));
    assert_eq!(check(&io, &active, same.clone()), Ok(()));
    assert!(check(&io, &MapEntries::new(), same).is_err());

    // on its own this would be fine
    let unrouted = single("a", 1, MapEntry::unrouted());
    assert_eq!(check(&io, &MapEntries::new(), unrouted.clone()), Ok(()));
    let error = check(&io, &active, unrouted).unwrap_err();
    assert_eq!(
        error.to_string(),
        r#"output "a": channels of input "madi" can only be routed in blocks of 2, but the block starting at input channel 0 is incomplete"#
    );

    let block = |first| {
        let entries = [
            (2, MapEntry::routed("madi", first)),
            (3, MapEntry::routed("madi", first + 1)),
        ];
        MapEntries::from([("a".to_owned(), BTreeMap::from(entries))])
    };
    assert_eq!(check(&io, &active, block(2)), Ok(()));
    let error = check(&io, &active, block(4)).unwrap_err();
    assert_eq!(
        error.to_string(),
        r#"output "a", channel 2: channels of input "madi" can't be reordered, but the offset differs from that of the preceding ones"#
    );

    let other_input = single("a", 5, MapEntry::routed("aes", 0));
    assert_eq!(check(&io, &active, other_input), Ok(()));
}

#[test]
fn repeated_blocks() {
    let io = io(true, 2, json!(null));
    let check = |sources: [Option<u32>; 4]| {
        let action = MapEntries::from([("a".to_owned(), madi(sources))]);
        check(&io, &MapEntries::new(), action)
    };
    assert_eq!(check([Some(0), Some(1), Some(0), Some(1)]), Ok(()));
    // out-of-block route which devices must reject according to AMWA's test suite
    assert!(check([Some(0), Some(0), None, None]).is_err());
    assert_eq!(
        check([Some(2), Some(3), Some(2), None]),
        Err(ConstraintError::IncompleteBlock {
            output: "a".to_owned(),
            input: "madi".to_owned(),
            block_start: 2,
            block_size: 2,
        })
    );
}

/// Neither overflows nor takes forever.
#[test]
fn excessive_block_size() {
    let io = io(false, u32::MAX, json!(null));
    let action = single("a", 0, MapEntry::routed("madi", 63));
    let error = check(&io, &MapEntries::new(), action).unwrap_err();
    assert!(matches!(
        error,
        ConstraintError::IncompleteBlock { block_start: 0, .. }
    ));
}

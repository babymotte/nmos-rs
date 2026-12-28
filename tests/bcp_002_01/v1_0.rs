use crate::spec::Spec;
use nmos_rs::{bcp_002_01::v1_0::*, common::Tags, uuid::Uuid};
use serde_json::json;

const REGISTER: Spec = Spec("parameter-registers/tags");

fn tags(hints: &[&str]) -> Tags {
    let hints = hints.iter().map(|s| s.to_string()).collect();
    Tags::from([(GROUP_HINT.to_owned(), hints)])
}

fn is_valid(tags: &Tags) -> bool {
    REGISTER.validate("tags_register", &json!(tags)).is_ok()
}

fn hint(group: &str, role: &str) -> GroupHint {
    GroupHint::new(group, role).unwrap()
}

#[test]
fn tag_is_registered() {
    assert!(!REGISTER.schema("tags_register")["properties"][GROUP_HINT].is_null());
}

/// The format is accepted if and only if it conforms to the schema.
#[test]
fn format() {
    for (s, expected) in [
        (
            "Playout Master:Audio 1 – 2ch",
            Some(hint("Playout Master", "Audio 1 – 2ch")),
        ),
        (
            "tally:left:node",
            Some(hint("tally", "left").with_scope(GroupScope::Node)),
        ),
        ("a:b:device", Some(hint("a", "b"))),
        (":", Some(hint("", ""))),
        ("a", None),
        ("a:b:", None),
        ("a:b:system", None),
        ("a:b:Node", None),
        ("a:b:node:", None),
        ("a:b:c:node", None),
    ] {
        let tags = tags(&[s]);
        assert_eq!(is_valid(&tags), expected.is_some(), "{s}");
        assert_eq!(natural_group(&tags).ok().flatten(), expected, "{s}");
        if let Some(hint) = expected {
            // the default scope is omitted
            assert_eq!(hint.to_string(), s.strip_suffix(":device").unwrap_or(s));
        }
    }
    assert_eq!(
        "a".parse::<GroupHint>().unwrap_err().to_string(),
        r#"invalid group hint: "a""#
    );

    // these would result in something else
    assert!(GroupHint::new("a:b", "c").is_err());
    assert!(GroupHint::new("a", "b:node").is_err());
}

#[test]
fn natural_group_is_the_first_one() {
    let all = |tags: &Tags| group_hints(tags).collect::<Result<Vec<_>, _>>();
    let pip = hint("MV PIP 1", "Video");
    let tally = hint("tally", "left").with_scope(GroupScope::Node);

    let both = tags(&["MV PIP 1:Video", "tally:left:node"]);
    assert_eq!(natural_group(&both), Ok(Some(pip.clone())));
    assert_eq!(all(&both), Ok(vec![pip, tally.clone()]));

    let no_natural_group = tags(&["", "tally:left:node"]);
    assert!(is_valid(&no_natural_group));
    assert_eq!(natural_group(&no_natural_group), Ok(None));
    assert_eq!(all(&no_natural_group), Ok(vec![tally]));

    for none in [Tags::new(), tags(&[]), tags(&[""])] {
        assert!(is_valid(&none));
        assert_eq!(natural_group(&none), Ok(None));
        assert_eq!(all(&none), Ok(vec![]));
    }

    // a malformed hint doesn't affect the others
    let malformed = tags(&["a:b", "c"]);
    assert_eq!(natural_group(&malformed), Ok(Some(hint("a", "b"))));
    let valid: Vec<_> = group_hints(&malformed).map(|hint| hint.is_ok()).collect();
    assert_eq!(valid, [true, false]);
}

#[test]
fn set() {
    let mut actual = Tags::from([("location".to_owned(), vec!["Studio 1".to_owned()])]);
    let other = actual.clone();
    let mut check = |natural: Option<GroupHint>, others: Vec<GroupHint>, expected: &[&str]| {
        set_group_hints(&mut actual, natural, others);
        assert!(is_valid(&actual));
        assert_eq!(actual["location"], ["Studio 1"]);
        assert_eq!(actual.get(GROUP_HINT), tags(expected).get(GROUP_HINT));
    };
    let node = hint("c", "d").with_scope(GroupScope::Node);
    check(Some(hint("a", "b")), vec![], &["a:b"]);
    check(
        Some(hint("a", "b")),
        vec![node.clone()],
        &["a:b", "c:d:node"],
    );
    check(None, vec![node], &["", "c:d:node"]);

    set_group_hints(&mut actual, None, []);
    assert_eq!(actual, other);
}

#[test]
fn group_ids() {
    let [node, node_2, device, device_2] = [1, 2, 3, 4].map(Uuid::from_u128);
    let in_device = |role: &str| hint("Camera", role);
    let in_node = |role: &str| in_device(role).with_scope(GroupScope::Node);

    let id = in_device("Video").group_id(device, node);
    assert_eq!(id, in_device("Audio").group_id(device, node));
    assert_ne!(id, in_device("Video").group_id(device_2, node));
    assert_ne!(id, hint("Monitor", "Video").group_id(device, node));

    let id = in_node("Video").group_id(device, node);
    assert_eq!(id, in_node("Audio").group_id(device_2, node));
    assert_ne!(id, in_node("Video").group_id(device, node_2));
    assert_ne!(id, in_device("Video").group_id(device, node));
}

use super::{ConstraintSet, Parameter, ParameterValue, StreamParameters};
use crate::{
    common::Transport,
    is_04::{
        self,
        v1_3::{Format, MediaType},
    },
};
use std::{cmp::Ordering, collections::BTreeSet};

/// Whether a receiver accepts the stream of a sender, see
/// [`Receiver::check_compatibility`](is_04::v1_3::Receiver::check_compatibility).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Compatibility {
    /// The reasons why the receiver doesn't accept the stream. Empty if it does
    pub mismatches: Vec<Mismatch>,
    /// The constraint sets which are satisfied by the stream, starting with the one the receiver
    /// prefers most. Also empty if the receiver doesn't have any constraint sets
    pub matching: Vec<ConstraintSet>,
    /// Parameters which couldn't be checked, but may cause the receiver to reject the stream, e.g.
    /// [`Parameter::PacketTime`] if it wasn't provided
    pub unknown: Vec<Parameter>,
    /// The parameters of the stream, e.g. for finding out by means of [`ConstraintSet::evaluate`]
    /// why a constraint set is not satisfied
    pub stream: StreamParameters,
}

impl Compatibility {
    /// Whether the receiver accepts the stream as far as known, i.e. regardless of
    /// [`unknown`](Self::unknown) parameters.
    pub fn is_compatible(&self) -> bool {
        self.mismatches.is_empty()
    }
}

/// A reason why a receiver doesn't accept a stream.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Mismatch {
    /// The transports are different
    #[error("the sender uses {sender}, but the receiver requires {receiver}")]
    Transport {
        /// Transport of the sender
        sender: Transport,
        /// Transport of the receiver
        receiver: Transport,
    },
    /// The formats are different
    #[error("the format of the flow is {flow:?}, but the receiver requires {receiver:?}")]
    Format {
        /// Format of the flow
        flow: Format,
        /// Format of the receiver
        receiver: Format,
    },
    /// The media type is not one of those accepted by the receiver
    #[error("the receiver doesn't accept the media type {media_type}")]
    MediaType {
        /// Media type of the flow
        media_type: MediaType,
    },
    /// The IS-07 event type is not one of those accepted by the receiver
    #[error("the receiver doesn't accept the event type {event_type}")]
    EventType {
        /// Event type of the flow
        event_type: String,
    },
    /// None of the receiver's enabled constraint sets is satisfied
    #[error("the stream doesn't satisfy any of the receiver's constraint sets")]
    ConstraintSets,
}

/// A transport without a subclassification, e.g. `rtp`, includes all of its subclassifications,
/// e.g. `rtp.mcast`. Versions are ignored.
fn is_matching_transport(sender: &Transport, receiver: &Transport) -> bool {
    fn split(transport: &Transport) -> (&str, Option<&str>) {
        let transport = transport.as_str();
        let transport = transport.split_once('/').map_or(transport, |(t, _)| t);
        match transport.split_once('.') {
            Some((base, subclassification)) => (base, Some(subclassification)),
            None => (transport, None),
        }
    }

    let (sender_base, sender) = split(sender);
    let (receiver_base, receiver) = split(receiver);
    sender_base == receiver_base && (sender.is_none() || receiver.is_none() || sender == receiver)
}

/// Whether an IS-07 event type matches another one, which may end with a wildcard. `number/*`
/// matches `number/temperature/C` as well as `number`.
fn is_matching_event_type(event_type: &str, accepted: &str) -> bool {
    match accepted.strip_suffix("/*") {
        Some(base) => event_type
            .strip_prefix(base)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/')),
        None => accepted == "*" || accepted == event_type,
    }
}

impl ParameterValue {
    /// Like `compare`, but considers wildcards in IS-07 event types.
    pub(super) fn compare_event_types(&self, accepted: &Self) -> Option<Ordering> {
        match (self, accepted) {
            (Self::String(a), Self::String(b)) if is_matching_event_type(a, b) => {
                Some(Ordering::Equal)
            }
            _ => self.compare(accepted),
        }
    }
}

macro_rules! impl_receiver {
    ($($version:ident $(, $event_types:ident)?;)+) => {
        $(
            impl is_04::$version::Receiver {
                /// Checks whether the receiver accepts the stream of a sender.
                ///
                /// Takes the transport, the format, all capabilities defined by IS-04 and the
                /// constraint sets according to BCP-004-01 into account. The flow has to be the one
                /// of the sender, and the source has to be the one of the flow. This is not
                /// checked.
                ///
                /// `additional` contains parameters which are not part of IS-04, such as the packet
                /// time. They take precedence over those of the resources. If it is empty, the
                /// respective constraints can't be checked, see [`Compatibility::unknown`].
                ///
                /// If either the sender or the receiver doesn't specify whether it uses unicast or
                /// multicast, the transports are considered compatible.
                ///
                /// Fails if the constraint sets are malformed.
                pub fn check_compatibility(
                    &self,
                    source: &is_04::$version::Source,
                    flow: &is_04::$version::Flow,
                    sender: &is_04::$version::Sender,
                    additional: StreamParameters,
                ) -> Result<Compatibility, serde_json::Error> {
                    let stream = StreamParameters::from(source)
                        .merge(flow)
                        .merge(sender)
                        .merge(additional);
                    let mut mismatches = Vec::new();
                    let mut unknown = BTreeSet::new();

                    if !is_matching_transport(&sender.transport, &self.transport) {
                        mismatches.push(Mismatch::Transport {
                            sender: sender.transport.clone(),
                            receiver: self.transport.clone(),
                        });
                    }

                    if flow.format() != self.format {
                        mismatches.push(Mismatch::Format {
                            flow: flow.format(),
                            receiver: self.format,
                        });
                    }

                    let media_type = flow.media_type();
                    let is_accepted =
                        |t: &MediaType| t.as_str().eq_ignore_ascii_case(media_type.as_str());
                    if let Some(accepted) = &self.caps.media_types
                        && !accepted.iter().any(is_accepted)
                    {
                        mismatches.push(Mismatch::MediaType {
                            media_type: media_type.clone(),
                        });
                    }

                    $(
                        if let Some(accepted) = &self.caps.$event_types {
                            match stream.get(&Parameter::EventType) {
                                Some(ParameterValue::String(event_type)) => {
                                    if !accepted.iter().any(|a| is_matching_event_type(event_type, a)) {
                                        mismatches.push(Mismatch::EventType {
                                            event_type: event_type.clone(),
                                        });
                                    }
                                }
                                _ => {
                                    unknown.insert(Parameter::EventType);
                                }
                            }
                        }
                    )?

                    let mut matching = Vec::new();
                    if let Some(constraint_sets) = self.caps.constraint_sets()? {
                        matching.extend(constraint_sets.matching(&stream).into_iter().cloned());
                        if matching.is_empty() {
                            mismatches.push(Mismatch::ConstraintSets);
                        }
                        // a single constraint set is sufficient, so the others don't matter if
                        // there is one without any unknown parameters
                        let evaluations: Vec<_> =
                            matching.iter().map(|set| set.evaluate(&stream)).collect();
                        if !evaluations.iter().any(|e| e.is_fully_satisfied()) {
                            unknown.extend(evaluations.into_iter().flat_map(|e| e.unknown));
                        }
                    }

                    Ok(Compatibility {
                        mismatches,
                        matching,
                        unknown: unknown.into_iter().collect(),
                        stream,
                    })
                }
            }
        )+
    };
}
impl_receiver!(v1_1; v1_2; v1_3, event_types;);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transports() {
        let matches = |sender: &str, receiver: &str| {
            let transport = |t: &str| Transport::from(format!("urn:x-nmos:transport:{t}"));
            is_matching_transport(&transport(sender), &transport(receiver))
        };
        assert!(matches("rtp.mcast", "rtp.mcast"));
        assert!(matches("rtp.mcast", "rtp"));
        assert!(matches("rtp.ucast", "rtp"));
        assert!(matches("rtp", "rtp.mcast"));
        assert!(matches("rtp.mcast/v1.0", "rtp"));
        assert!(matches("rtp/v1.0", "rtp.mcast"));
        assert!(!matches("rtp.mcast", "rtp.ucast"));
        assert!(!matches("mqtt", "websocket"));
        assert!(!matches("rtp", "rtpx"));
    }

    /// The examples in the section "Event types capability management" of IS-07.
    #[test]
    fn event_types() {
        assert!(is_matching_event_type("number/temperature/C", "number/*"));
        assert!(is_matching_event_type(
            "number/temperature/C",
            "number/temperature/*"
        ));
        assert!(is_matching_event_type(
            "number/temperature/C",
            "number/temperature/C"
        ));
        assert!(is_matching_event_type("number", "number/*"));
        assert!(is_matching_event_type("boolean", "*"));
        assert!(!is_matching_event_type(
            "number/temperature/F",
            "number/temperature/C"
        ));
        assert!(!is_matching_event_type("number", "number/temperature/*"));
        assert!(!is_matching_event_type("number/temperature/C", "number"));
        assert!(!is_matching_event_type("numbers", "number/*"));
        // invalid wildcards
        assert!(!is_matching_event_type(
            "number/temperature",
            "number/tempera*"
        ));
        assert!(!is_matching_event_type(
            "number/temperature/C",
            "number/*/C"
        ));
    }
}

use super::{Constraint, ReceiverPatch, SenderPatch};
use regex::Regex;
use serde::Serialize;
use serde_json::{Number, Value};
use std::{cmp::Ordering, collections::BTreeMap, net::IpAddr};

/// Transport parameters don't satisfy the constraints of a sender or receiver.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ConstraintError {
    /// The number of legs differs from that of the constraints
    #[error("expected {expected} leg(s) in transport_params, but there are {actual}")]
    LegCount {
        /// Number of legs of the constraints
        expected: usize,
        /// Number of legs of the request
        actual: usize,
    },
    /// The parameter is not listed in the constraints, i.e. the sender or receiver doesn't support it
    #[error("leg {leg}: `{parameter}` is not supported")]
    Unsupported {
        /// Index of the leg
        leg: usize,
        /// Name of the parameter
        parameter: String,
    },
    /// The value of a parameter violates its constraint
    #[error("leg {leg}: `{parameter}` {violation}")]
    Violation {
        /// Index of the leg
        leg: usize,
        /// Name of the parameter
        parameter: String,
        /// The reason why the value is not permitted
        violation: Violation,
    },
    /// The transport parameters can't be represented as JSON object
    #[error("leg {leg}: invalid transport parameters: {message}")]
    InvalidParams {
        /// Index of the leg
        leg: usize,
        /// Description of the problem
        message: String,
    },
}

/// The reason why a value violates a [`Constraint`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Violation {
    /// The value is less than the minimum
    #[error("is {value}, but the minimum is {minimum}")]
    BelowMinimum {
        /// The offending value
        value: Number,
        /// The minimum
        minimum: Number,
    },
    /// The value is greater than the maximum
    #[error("is {value}, but the maximum is {maximum}")]
    AboveMaximum {
        /// The offending value
        value: Number,
        /// The maximum
        maximum: Number,
    },
    /// The value is not one of the permitted ones
    #[error("is {value}, but has to be one of {}", Value::from(permitted.as_slice()))]
    NotPermitted {
        /// The offending value
        value: Value,
        /// The permitted values
        permitted: Vec<Value>,
    },
    /// The value doesn't match the pattern
    #[error("is {value:?}, but has to match the pattern {pattern:?}")]
    PatternMismatch {
        /// The offending value
        value: String,
        /// The pattern
        pattern: String,
    },
    /// The pattern of the constraint is invalid or uses features which are not supported by the
    /// `regex` crate, e.g. look-around. The value may or may not be permitted
    #[error("can't be checked, because the pattern {pattern:?} is not supported")]
    UnsupportedPattern {
        /// The pattern
        pattern: String,
    },
}

impl Constraint {
    /// Checks whether a value satisfies this constraint.
    ///
    /// Follows the semantics of JSON schema: `minimum` and `maximum` only apply to numbers, and
    /// `pattern` only applies to strings and may match any part of them. As an exception, IP
    /// addresses in `enum` are compared by value, i.e. regardless of how they are formatted.
    ///
    /// There is no special treatment of `auto`, since whether it is exempt from the constraint
    /// depends on the parameter.
    pub fn check(&self, value: &Value) -> Result<(), Violation> {
        if let Value::Number(number) = value {
            if let Some(minimum) = &self.minimum
                && compare(number, minimum) == Some(Ordering::Less)
            {
                return Err(Violation::BelowMinimum {
                    value: number.clone(),
                    minimum: minimum.clone(),
                });
            }
            if let Some(maximum) = &self.maximum
                && compare(number, maximum) == Some(Ordering::Greater)
            {
                return Err(Violation::AboveMaximum {
                    value: number.clone(),
                    maximum: maximum.clone(),
                });
            }
        }

        if let Some(permitted) = &self.enumeration
            && !permitted.iter().any(|permitted| equal(value, permitted))
        {
            return Err(Violation::NotPermitted {
                value: value.clone(),
                permitted: permitted.clone(),
            });
        }

        if let (Value::String(value), Some(pattern)) = (value, &self.pattern) {
            let regex = Regex::new(pattern).map_err(|_| Violation::UnsupportedPattern {
                pattern: pattern.clone(),
            })?;
            if !regex.is_match(value) {
                return Err(Violation::PatternMismatch {
                    value: value.clone(),
                    pattern: pattern.clone(),
                });
            }
        }

        Ok(())
    }
}

/// Compares numbers by value, regardless of whether they are represented as integer or float.
fn compare(a: &Number, b: &Number) -> Option<Ordering> {
    match (a.as_i128(), b.as_i128()) {
        (Some(a), Some(b)) => Some(a.cmp(&b)),
        _ => a.as_f64()?.partial_cmp(&b.as_f64()?),
    }
}

fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => compare(a, b) == Some(Ordering::Equal),
        (Value::String(a), Value::String(b)) => {
            a == b
                || matches!(
                    (a.parse::<IpAddr>(), b.parse::<IpAddr>()),
                    (Ok(a), Ok(b)) if a == b
                )
        }
        _ => a == b,
    }
}

/// Parameters of senders for which `auto` has no special meaning.
const SENDER_PARAMS_WITHOUT_AUTO: &[&str] = &[
    "broker_topic",
    "connection_status_broker_topic",
    "fec_block_height",
    "fec_block_width",
    "fec_enabled",
    "fec_mode",
    "fec_type",
    "rtcp_enabled",
    "rtp_enabled",
];

/// Parameters of receivers for which `auto` has no special meaning.
const RECEIVER_PARAMS_WITHOUT_AUTO: &[&str] = &[
    "broker_topic",
    "connection_status_broker_topic",
    "connection_uri",
    "fec_enabled",
    "multicast_ip",
    "rtcp_enabled",
    "rtp_enabled",
    "source_ip",
];

pub(crate) fn check_sender_params<P: Serialize>(
    params: Option<&[P]>,
    constraints: &[BTreeMap<String, Constraint>],
) -> Result<(), ConstraintError> {
    check_params(params, constraints, SENDER_PARAMS_WITHOUT_AUTO)
}

pub(crate) fn check_receiver_params<P: Serialize>(
    params: Option<&[P]>,
    constraints: &[BTreeMap<String, Constraint>],
) -> Result<(), ConstraintError> {
    check_params(params, constraints, RECEIVER_PARAMS_WITHOUT_AUTO)
}

fn check_params<P: Serialize>(
    params: Option<&[P]>,
    constraints: &[BTreeMap<String, Constraint>],
    without_auto: &[&str],
) -> Result<(), ConstraintError> {
    let Some(params) = params else {
        return Ok(());
    };

    if params.len() != constraints.len() {
        return Err(ConstraintError::LegCount {
            expected: constraints.len(),
            actual: params.len(),
        });
    }

    for (leg, (params, constraints)) in params.iter().zip(constraints).enumerate() {
        let invalid = |message| ConstraintError::InvalidParams { leg, message };
        let params = match serde_json::to_value(params) {
            Ok(Value::Object(params)) => params,
            Ok(_) => return Err(invalid("not an object".to_owned())),
            Err(e) => return Err(invalid(e.to_string())),
        };

        for (parameter, value) in params {
            let Some(constraint) = constraints.get(&parameter) else {
                return Err(ConstraintError::Unsupported { leg, parameter });
            };
            // must always be supported where the specification permits it
            if value == "auto" && !without_auto.contains(&parameter.as_str()) {
                continue;
            }
            if let Err(violation) = constraint.check(&value) {
                return Err(ConstraintError::Violation {
                    leg,
                    parameter,
                    violation,
                });
            }
        }
    }

    Ok(())
}

impl<P: Serialize> SenderPatch<P> {
    /// Checks whether the transport parameters satisfy the constraints of the sender, as returned
    /// by its `/constraints` endpoint.
    ///
    /// Returns the first problem found. In addition to the constraints on the values, the number
    /// of legs has to match and all parameters have to be listed in the constraints. `auto` is
    /// always accepted, except for parameters which don't support it according to the
    /// specification.
    ///
    /// This does not check whether untyped parameters conform to the specification itself. Use
    /// `convert_params` for that.
    pub fn check_constraints(
        &self,
        constraints: &[BTreeMap<String, Constraint>],
    ) -> Result<(), ConstraintError> {
        check_sender_params(self.transport_params.as_deref(), constraints)
    }
}

impl<P: Serialize> ReceiverPatch<P> {
    /// Checks whether the transport parameters satisfy the constraints of the receiver, as returned
    /// by its `/constraints` endpoint.
    ///
    /// Returns the first problem found. In addition to the constraints on the values, the number
    /// of legs has to match and all parameters have to be listed in the constraints. `auto` is
    /// always accepted, except for parameters which don't support it according to the
    /// specification.
    ///
    /// This does not check whether untyped parameters conform to the specification itself. Use
    /// `convert_params` for that.
    pub fn check_constraints(
        &self,
        constraints: &[BTreeMap<String, Constraint>],
    ) -> Result<(), ConstraintError> {
        check_receiver_params(self.transport_params.as_deref(), constraints)
    }
}

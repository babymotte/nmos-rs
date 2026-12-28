use crate::common::{TaiTimestamp, required_nullable};
use serde::{Deserialize, Serialize};

/// When to activate staged parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActivationMode {
    /// Upon receipt of the request
    #[serde(rename = "activate_immediate")]
    Immediate,
    /// At the requested time
    #[serde(rename = "activate_scheduled_absolute")]
    ScheduledAbsolute,
    /// After the requested time has elapsed since the receipt of the request
    #[serde(rename = "activate_scheduled_relative")]
    ScheduledRelative,
}

/// The activation settings of a `PATCH` request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivationRequest {
    /// Mode of activation, `None` cancels a scheduled activation
    #[serde(deserialize_with = "required_nullable")]
    pub mode: Option<ActivationMode>,
    /// Point in time or, if the mode is [`ActivationMode::ScheduledRelative`], a duration. Must be
    /// `None` unless the activation is scheduled
    #[serde(default)]
    pub requested_time: Option<TaiTimestamp>,
}

impl ActivationRequest {
    /// Activates the staged parameters immediately.
    pub const fn immediate() -> Self {
        Self {
            mode: Some(ActivationMode::Immediate),
            requested_time: None,
        }
    }

    /// Activates the staged parameters at a point in time.
    pub const fn at(time: TaiTimestamp) -> Self {
        Self {
            mode: Some(ActivationMode::ScheduledAbsolute),
            requested_time: Some(time),
        }
    }

    /// Activates the staged parameters after a duration.
    pub const fn after(duration: TaiTimestamp) -> Self {
        Self {
            mode: Some(ActivationMode::ScheduledRelative),
            requested_time: Some(duration),
        }
    }

    /// Cancels a scheduled activation.
    pub const fn cancel() -> Self {
        Self {
            mode: None,
            requested_time: None,
        }
    }
}

/// The state of the activation of a sender or receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activation {
    /// Mode of activation, `None` if no activation is scheduled
    #[serde(deserialize_with = "required_nullable")]
    pub mode: Option<ActivationMode>,
    /// The time which was requested. Point in time or, if the mode is
    /// [`ActivationMode::ScheduledRelative`], a duration
    #[serde(deserialize_with = "required_nullable")]
    pub requested_time: Option<TaiTimestamp>,
    /// Point in time at which the activation did or will actually occur
    #[serde(deserialize_with = "required_nullable")]
    pub activation_time: Option<TaiTimestamp>,
}

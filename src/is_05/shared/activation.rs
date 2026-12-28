use crate::common::{ActivationMode, TaiTimestamp, required_nullable};
use serde::{Deserialize, Serialize};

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

//! Generic opt-in actions between public objects. The project implements effects.
use crate::api::{GameError, ObjectId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InteractionSpec {
    /// Maximum center-to-center distance in world units; None means unlimited.
    pub max_distance: Option<f32>,
    pub enabled: bool,
}
impl InteractionSpec {
    pub fn validate(&self, key: &str) -> Result<(), GameError> {
        validate_key(key)?;
        if self.max_distance.is_some_and(|r| !r.is_finite() || r < 0.) {
            return Err(GameError::InvalidCommand("invalid interaction distance".into()));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InteractionOutcome { Accepted, InactiveSource, InactiveTarget, UnknownAction, Disabled, OutOfRange }
impl InteractionOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Accepted => "accepted", Self::InactiveSource => "inactive_source",
            Self::InactiveTarget => "inactive_target", Self::UnknownAction => "unknown_action",
            Self::Disabled => "disabled", Self::OutOfRange => "out_of_range",
        }
    }
}
#[derive(Clone, Debug)]
pub enum InteractionCommand {
    Configure { target: ObjectId, key: String, spec: InteractionSpec },
    Remove { target: ObjectId, key: String },
    Request { source: ObjectId, target: ObjectId, key: String },
}
impl InteractionCommand {
    pub fn target_object(&self) -> Option<ObjectId> {
        match self {
            Self::Configure { target, .. } | Self::Remove { target, .. } => Some(*target),
            // Requests are evaluated at execution time, including missing actors.
            Self::Request { .. } => None,
        }
    }
    pub fn validate(&self) -> Result<(), GameError> {
        match self {
            Self::Configure { key, spec, .. } => spec.validate(key),
            Self::Remove { key, .. } | Self::Request { key, .. } => validate_key(key),
        }
    }
}
pub(crate) fn validate_key(key: &str) -> Result<(), GameError> {
    if key.is_empty() || key.len() > 128 {
        return Err(GameError::InvalidCommand("key must contain 1..=128 bytes".into()));
    }
    Ok(())
}

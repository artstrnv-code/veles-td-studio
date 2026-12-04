//! World-owned interaction registry and persistent project state.
use super::*;
use crate::{interactions::{InteractionCommand, InteractionOutcome, InteractionSpec, validate_key},
    script_state::{ScriptState, ScriptStateCommand, MAX_STATE_KEYS}};
use serde_json::Value;

impl Game {
    pub fn configure_interaction(&mut self, target: ObjectId, key: &str, spec: InteractionSpec) -> Result<(), GameError> {
        spec.validate(key)?;
        if self.lifecycle_state(target) != LifecycleState::Active {
            return Err(GameError::InvalidCommand("interaction target is not active".into()));
        }
        self.interactions.entry(target.0).or_default().insert(key.into(), spec);
        Ok(())
    }
    pub fn remove_interaction(&mut self, target: ObjectId, key: &str) -> Result<bool, GameError> {
        validate_key(key)?;
        self.entity_of(target)?;
        let removed = self.interactions.get_mut(&target.0).is_some_and(|m| m.remove(key).is_some());
        if self.interactions.get(&target.0).is_some_and(|m| m.is_empty()) { self.interactions.remove(&target.0); }
        Ok(removed)
    }
    pub fn interaction_spec(&self, target: ObjectId, key: &str) -> Option<InteractionSpec> {
        self.interactions.get(&target.0)?.get(key).copied()
    }
    pub fn interaction_readiness(&self, source: ObjectId, target: ObjectId, key: &str) -> InteractionOutcome {
        use InteractionOutcome::*;
        if self.lifecycle_state(source) != LifecycleState::Active { return InactiveSource; }
        if self.lifecycle_state(target) != LifecycleState::Active { return InactiveTarget; }
        let Some(spec) = self.interaction_spec(target, key) else { return UnknownAction; };
        if !spec.enabled { return Disabled; }
        if let Some(max) = spec.max_distance {
            let (Some(a), Some(b)) = (self.position(source), self.position(target)) else { return OutOfRange; };
            // f64 avoids f32 overflow when comparing large finite coordinates.
            let dx = f64::from(a.x) - f64::from(b.x);
            let dy = f64::from(a.y) - f64::from(b.y);
            if !dx.is_finite() || !dy.is_finite() || dx.hypot(dy) > f64::from(max) { return OutOfRange; }
        }
        Accepted
    }
    /// Emit one outcome per valid request. A rejection is normal gameplay, not an API fault.
    pub fn request_interaction(&mut self, source: ObjectId, target: ObjectId, key: &str) -> Result<InteractionOutcome, GameError> {
        validate_key(key)?;
        let outcome = self.interaction_readiness(source, target, key);
        self.events.push(GameEvent::Interaction { source, target, key: key.into(), outcome });
        Ok(outcome)
    }
    pub(super) fn apply_interaction_command(&mut self, command: InteractionCommand) -> Result<(), GameError> {
        match command {
            InteractionCommand::Configure { target, key, spec } => self.configure_interaction(target, &key, spec),
            InteractionCommand::Remove { target, key } => self.remove_interaction(target, &key).map(|_| ()),
            InteractionCommand::Request { source, target, key } => self.request_interaction(source, target, &key).map(|_| ()),
        }
    }
    pub fn script_state(&self) -> &ScriptState { &self.script_state }
    pub fn script_value(&self, scope: Option<ObjectId>, key: &str) -> Option<&Value> {
        self.script_state.get(&scope.map_or(0, |id| id.0))?.get(key)
    }
    pub fn set_script_value(&mut self, scope: Option<ObjectId>, key: &str, value: Value) -> Result<(), GameError> {
        ScriptStateCommand::Set { scope, key: key.into(), value: value.clone() }.validate()?;
        if let Some(id) = scope { self.entity_of(id)?; }
        let values = self.script_state.entry(scope.map_or(0, |id| id.0)).or_default();
        if !values.contains_key(key) && values.len() >= MAX_STATE_KEYS {
            return Err(GameError::InvalidCommand("too many script state keys in scope".into()));
        }
        values.insert(key.into(), value);
        Ok(())
    }
    pub fn remove_script_value(&mut self, scope: Option<ObjectId>, key: &str) -> Result<bool, GameError> {
        ScriptStateCommand::Remove { scope, key: key.into() }.validate()?;
        if let Some(id) = scope { self.entity_of(id)?; }
        let id = scope.map_or(0, |id| id.0);
        let removed = self.script_state.get_mut(&id).is_some_and(|m| m.remove(key).is_some());
        if self.script_state.get(&id).is_some_and(|m| m.is_empty()) { self.script_state.remove(&id); }
        Ok(removed)
    }
    pub(super) fn apply_script_state_command(&mut self, command: ScriptStateCommand) -> Result<(), GameError> {
        match command {
            ScriptStateCommand::Set { scope, key, value } => self.set_script_value(scope, &key, value),
            ScriptStateCommand::Remove { scope, key } => self.remove_script_value(scope, &key).map(|_| ()),
        }
    }
    /// For host-controlled rebinding after restoring a checkpoint, not a spawn event.
    pub fn authored_objects(&self) -> Vec<(ObjectId, String)> {
        let mut result: Vec<_> = self.entities.keys().filter_map(|&id| self.definition_id_of(id).map(|name| (id, name.to_owned()))).collect();
        result.sort_by_key(|(id, _)| id.0);
        result
    }
}

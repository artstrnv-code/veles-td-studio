//! Generic named actions. Costs and readiness are validated before activation;
//! gameplay effects are supplied by event subscribers, not by the core.
use crate::{GameError, GameTick, resources::ResourceBank, status::seconds_to_ticks};
use bevy_ecs::prelude::Component;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct AbilitySpec {
    pub cooldown_seconds: f32,
    pub costs: Vec<(String, u64)>,
}
impl AbilitySpec {
    pub fn validate(&self, key: &str) -> Result<(), GameError> {
        if key.trim().is_empty() || key.len() > 128 || !self.cooldown_seconds.is_finite() || self.cooldown_seconds < 0.0 {
            return Err(GameError::InvalidCommand("invalid ability definition".into()));
        }
        let mut totals = BTreeMap::<&str, u64>::new();
        for (key, amount) in &self.costs {
            if key.trim().is_empty() || key.len() > 128 { return Err(GameError::InvalidCommand("invalid ability resource".into())); }
            let total = totals.entry(key.as_str()).or_default();
            *total = total.checked_add(*amount).ok_or_else(|| GameError::InvalidCommand("ability cost overflow".into()))?;
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityReadiness { Ready, Missing, Disabled, Cooldown, Dead, InsufficientResources }

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AbilitySlot {
    pub spec: AbilitySpec,
    pub enabled: bool,
    pub cooldown_ticks: u64,
    pub remaining_ticks: u64,
}
#[derive(Component, Default, Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct AbilitySlots {
    entries: BTreeMap<String, AbilitySlot>,
}
impl AbilitySlots {
    pub(crate) fn valid(&self, tick: GameTick) -> bool {
        self.entries.iter().all(|(key, slot)| {
            if slot.spec.validate(key).is_err() { return false; }
            let expected = if slot.spec.cooldown_seconds == 0. { Some(0) } else { seconds_to_ticks(slot.spec.cooldown_seconds, tick.hertz()).ok().map(u64::from) };
            expected == Some(slot.cooldown_ticks) && slot.remaining_ticks <= slot.cooldown_ticks
        })
    }
    /// Reconfiguration resets cooldown and enables the action, as in pre8.
    pub fn configure(&mut self, key: String, spec: AbilitySpec, tick: GameTick) -> Result<(), GameError> {
        spec.validate(&key)?;
        let cooldown_ticks = if spec.cooldown_seconds == 0.0 { 0 } else { u64::from(seconds_to_ticks(spec.cooldown_seconds, tick.hertz())?) };
        self.entries.insert(key, AbilitySlot { spec, enabled: true, cooldown_ticks, remaining_ticks: 0 });
        Ok(())
    }
    pub fn slot(&self, key: &str) -> Option<&AbilitySlot> { self.entries.get(key) }
    pub fn set_enabled(&mut self, key: &str, enabled: bool) -> bool {
        if let Some(slot) = self.entries.get_mut(key) { slot.enabled = enabled; true } else { false }
    }
    pub fn remove(&mut self, key: &str) -> bool { self.entries.remove(key).is_some() }
    pub fn readiness(&self, key: &str, resources: &ResourceBank) -> Result<AbilityReadiness, GameError> {
        let Some(slot) = self.slot(key) else { return Ok(AbilityReadiness::Missing); };
        if !slot.enabled { return Ok(AbilityReadiness::Disabled); }
        if slot.remaining_ticks != 0 { return Ok(AbilityReadiness::Cooldown); }
        let costs: Vec<_> = slot.spec.costs.iter().map(|(k,v)| (k.as_str(), *v)).collect();
        if !resources.can_spend_all(&costs)? { return Ok(AbilityReadiness::InsufficientResources); }
        Ok(AbilityReadiness::Ready)
    }
    /// The entire payment succeeds before cooldown is committed.
    pub fn activate(&mut self, key: &str, resources: &mut ResourceBank) -> Result<bool, GameError> {
        if self.readiness(key, resources)? != AbilityReadiness::Ready { return Ok(false); }
        let slot = self.entries.get_mut(key).expect("ready slot exists");
        let costs: Vec<_> = slot.spec.costs.iter().map(|(k,v)| (k.as_str(), *v)).collect();
        if !resources.spend_all(&costs)? { return Ok(false); }
        slot.remaining_ticks = slot.cooldown_ticks;
        Ok(true)
    }
    pub fn advance(&mut self) {
        for slot in self.entries.values_mut() { slot.remaining_ticks = slot.remaining_ticks.saturating_sub(1); }
    }
    pub fn remaining(&self, key: &str, tick: GameTick) -> Option<f32> {
        self.slot(key).map(|slot| (slot.remaining_ticks as f64 / f64::from(tick.hertz())) as f32)
    }
}

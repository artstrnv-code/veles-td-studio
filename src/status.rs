//! Fixed-tick damage-over-time effects. No Lua runs inside ECS iteration.
//! A named effect is unique per target; reapplication refreshes its duration.
use crate::api::{GameError, ObjectId};
use bevy_ecs::prelude::Component;
use std::collections::BTreeMap;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PeriodicDamage {
    pub source: Option<ObjectId>,
    pub damage: f32,
    pub kind: Option<String>,
    /// Every interval, after quantizing user seconds to simulation ticks.
    pub interval_ticks: u32,
    pub until_next_tick: u32,
    pub remaining_ticks: u32,
}

#[derive(Component, Default, Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct StatusEffects {
    pub periodic: BTreeMap<String, PeriodicDamage>,
}

#[derive(Clone, Debug)]
pub struct DueDamage {
    pub target: ObjectId,
    pub key: String,
    pub source: Option<ObjectId>,
    pub damage: f32,
    pub kind: Option<String>,
}

/// Quantize durations upward: an effect never expires earlier than requested.
/// Uses f64 intermediate to reduce rounding artifacts at exact tick boundaries.
pub fn seconds_to_ticks(seconds: f32, ticks_per_second: u32) -> Result<u32, GameError> {
    if !seconds.is_finite() || seconds <= 0.0 {
        return Err(GameError::InvalidCommand(
            "status seconds must be finite and positive".into(),
        ));
    }
    let count = ((seconds as f64) * ticks_per_second as f64 - 1e-6)
        .ceil()
        .max(1.0);
    if count > u32::MAX as f64 {
        return Err(GameError::InvalidCommand(
            "status duration is too large".into(),
        ));
    }
    Ok(count as u32)
}

impl StatusEffects {
    pub fn tick(
        &mut self,
        target: ObjectId,
        due: &mut Vec<DueDamage>,
        expired: &mut Vec<(ObjectId, String)>,
    ) {
        self.periodic.retain(|key, effect| {
            effect.remaining_ticks -= 1;
            effect.until_next_tick -= 1;
            if effect.until_next_tick == 0 {
                due.push(DueDamage {
                    target,
                    key: key.clone(),
                    source: effect.source,
                    damage: effect.damage,
                    kind: effect.kind.clone(),
                });
                effect.until_next_tick = effect.interval_ticks;
            }
            if effect.remaining_ticks == 0 {
                expired.push((target, key.clone()));
                false
            } else {
                true
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quantizes_seconds() {
        assert_eq!(seconds_to_ticks(1.0, 30).unwrap(), 30);
        assert_eq!(seconds_to_ticks(1.0 / 30.0, 30).unwrap(), 1);
        assert!(seconds_to_ticks(0.0, 30).is_err());
    }
    #[test]
    fn last_tick_does_not_lose_damage() {
        let mut storage = StatusEffects::default();
        storage.periodic.insert(
            "burn".into(),
            PeriodicDamage {
                source: None,
                damage: 5.0,
                kind: None,
                interval_ticks: 2,
                until_next_tick: 2,
                remaining_ticks: 4,
            },
        );
        let mut due = vec![];
        let mut expired = vec![];
        for _ in 0..4 {
            storage.tick(ObjectId(1), &mut due, &mut expired);
        }
        assert_eq!(due.len(), 2);
        assert_eq!(expired, vec![(ObjectId(1), "burn".into())]);
    }
}

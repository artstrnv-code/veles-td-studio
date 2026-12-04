//! Reusable, faction-agnostic combat components.
//!
//! The simulation owns these components; Lua and Rust configure them through
//! the same command queue. A projectile is an actual ECS entity, not a side list.
use crate::api::{GameError, ObjectId};
use bevy_ecs::prelude::*;
use serde::Deserialize;

/// `projectile_speed == 0` is an immediate, single-target attack.
/// Positive speed spawns a swept projectile; it is never tied to a plant class.
#[derive(Clone, Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct WeaponSpec {
    pub range: f32,
    pub interval_seconds: f32,
    pub projectile_speed: f32,
    pub projectile_radius: f32,
    pub projectile_lifetime: f32,
    pub damage_kind: Option<String>,
}
impl WeaponSpec {
    pub fn validate(&self) -> Result<(), GameError> {
        let numbers = [
            self.range,
            self.interval_seconds,
            self.projectile_speed,
            self.projectile_radius,
            self.projectile_lifetime,
        ];
        if numbers.iter().any(|x| !x.is_finite() || *x < 0.0)
            || self.interval_seconds <= 0.0
            || (self.projectile_speed > 0.0 && self.projectile_lifetime <= 0.0)
            || self
                .damage_kind
                .as_ref()
                .is_some_and(|s| s.is_empty() || s.len() > 128)
        {
            return Err(GameError::InvalidCommand(
                "invalid weapon specification".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Component, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Weapon {
    pub spec: WeaponSpec,
    pub remaining_seconds: f32,
}

#[derive(Component, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Projectile {
    pub owner: ObjectId,
    pub direction_x: f32,
    pub direction_y: f32,
    pub speed: f32,
    pub radius: f32,
    pub remaining_seconds: f32,
    pub damage: f32,
    pub damage_kind: Option<String>,
}

/// Optional wave displacement perpendicular to a projectile's initial heading.
/// The longitudinal motion remains speed * time. The collision sweep uses the
/// chord between successive points (subdivide the tick for high frequencies).
#[derive(Component, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct SineTrajectory {
    pub amplitude: f32,
    pub angular_frequency: f32,
    pub phase: f32,
    pub elapsed: f32,
}
impl SineTrajectory {
    pub fn new(amplitude: f32, angular_frequency: f32, phase: f32) -> Result<Self, GameError> {
        if !amplitude.is_finite()
            || !angular_frequency.is_finite()
            || !phase.is_finite()
            || amplitude.abs() > 1_000_000.
            || angular_frequency.abs() > 100_000.
        {
            return Err(GameError::InvalidCommand("invalid sine trajectory".into()));
        }
        Ok(Self {
            amplitude,
            angular_frequency,
            phase,
            elapsed: 0.,
        })
    }
    pub fn lateral_delta(&self, dt: f32) -> f32 {
        self.amplitude
            * ((self.phase + self.angular_frequency * (self.elapsed + dt)).sin()
                - (self.phase + self.angular_frequency * self.elapsed).sin())
    }
}

/// Earliest point of intersection of a moving point and a target AABB, inflated
/// by the projectile radius (Minkowski sum). Returns t in 0..=1.
pub fn segment_aabb_t(
    from: (f32, f32),
    to: (f32, f32),
    center: (f32, f32),
    half_size: (f32, f32),
    radius: f32,
) -> Option<f32> {
    let mins = (
        center.0 - half_size.0 - radius,
        center.1 - half_size.1 - radius,
    );
    let maxs = (
        center.0 + half_size.0 + radius,
        center.1 + half_size.1 + radius,
    );
    let d = (to.0 - from.0, to.1 - from.1);
    let mut enter = 0.0_f32;
    let mut leave = 1.0_f32;
    for (pos, delta, lo, hi) in [(from.0, d.0, mins.0, maxs.0), (from.1, d.1, mins.1, maxs.1)] {
        if delta.abs() <= f32::EPSILON {
            if pos < lo || pos > hi {
                return None;
            }
        } else {
            let first = (lo - pos) / delta;
            let second = (hi - pos) / delta;
            enter = enter.max(first.min(second));
            leave = leave.min(first.max(second));
            if enter > leave {
                return None;
            }
        }
    }
    Some(enter)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swept_hit_detects_tunnelling() {
        let t = segment_aabb_t((0.0, 0.0), (100.0, 0.0), (50.0, 0.0), (2.0, 2.0), 1.0);
        assert!((t.unwrap() - 0.47).abs() < 0.0001);
    }
    #[test]
    fn swept_hit_rejects_other_lane() {
        assert_eq!(
            segment_aabb_t((0.0, 0.0), (100.0, 0.0), (50.0, 30.0), (2.0, 2.0), 1.0),
            None
        );
    }
    #[test]
    fn weapon_rejects_invalid_values() {
        let mut w = WeaponSpec {
            range: 100.0,
            interval_seconds: 1.0,
            projectile_speed: 400.0,
            projectile_radius: 2.0,
            projectile_lifetime: 2.0,
            damage_kind: None,
        };
        assert!(w.validate().is_ok());
        w.interval_seconds = 0.0;
        assert!(w.validate().is_err());
    }
}

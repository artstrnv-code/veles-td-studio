//! Generic single-slot protective equipment. Damage first consumes equipment
//! durability, then passes the remainder to the existing health component.
use bevy_ecs::prelude::Component;
use serde::Deserialize;
use crate::{Game, GameError, api::ObjectId};

#[derive(Component, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Armor {
    pub key: String,
    pub current: f32,
    pub max: f32,
}
impl Armor {
    pub fn new(key: String, durability: f32) -> Result<Self, GameError> {
        if key.trim().is_empty() || !durability.is_finite() || durability <= 0. {
            return Err(GameError::InvalidCommand("invalid armor key or durability".into()));
        }
        Ok(Self { key, current: durability, max: durability })
    }
    /// Return absorbed damage; caller passes the remainder to health.
    pub fn absorb(&mut self, damage: f32) -> f32 {
        let absorbed = self.current.min(damage);
        self.current = (self.current - absorbed).max(0.);
        absorbed
    }
}

/// Pure presentation profile, independent of animation state and armor math.
/// Each stage selects one named PAM layer while hiding the other stages.
#[derive(Clone, Debug, Deserialize)]
pub struct DamageAppearance {
    pub armor_key: String,
    pub durability: f32,
    pub armor_layers: [String; 3],
    pub armor_thresholds: [f32; 2],
    pub body_threshold: f32,
    pub body_intact: Vec<String>,
    pub body_damaged: Vec<String>,
}
impl DamageAppearance {
    pub fn from_toml(source: &str) -> Result<Self, GameError> {
        let p: Self = toml::from_str(source).map_err(|e| GameError::InvalidContent(e.to_string()))?;
        Armor::new(p.armor_key.clone(), p.durability)?;
        let [a,b] = p.armor_thresholds;
        if !(0. < b && b < a && a < 1. && 0. < p.body_threshold && p.body_threshold < 1.) {
            return Err(GameError::InvalidContent("invalid damage thresholds".into()));
        }
        let mut unique = std::collections::HashSet::new();
        if p.armor_layers.iter().chain(&p.body_intact).chain(&p.body_damaged)
            .any(|s| s.trim().is_empty() || !unique.insert(s.as_str())) {
            return Err(GameError::InvalidContent("empty or duplicate damage appearance layer".into()));
        }
        Ok(p)
    }
    pub fn equip(&self, game: &mut Game, id: ObjectId) -> Result<(), GameError> {
        game.equip_armor(id, self.armor_key.clone(), self.durability)
    }
    pub fn armor_stage(&self, armor: Option<&Armor>) -> Option<usize> {
        let a = armor.filter(|a| a.key == self.armor_key && a.current > 0.)?;
        let fraction = a.current / a.max;
        Some(if fraction <= self.armor_thresholds[1] { 2 }
            else if fraction <= self.armor_thresholds[0] { 1 } else { 0 })
    }
    /// Apply a visibility selection without restarting or advancing a clip.
    pub fn sync(&self, game: &mut Game, id: ObjectId) -> Result<(), GameError> {
        if !game.contains(id) { return Ok(()); }
        let stage = self.armor_stage(game.armor(id));
        let fraction = game.health(id).unwrap_or(0.) / game.max_health(id).unwrap_or(1.).max(f32::MIN_POSITIVE);
        let damaged = fraction <= self.body_threshold;
        let mut layers: Vec<(&str,bool)> = self.armor_layers.iter().enumerate()
            .map(|(i,s)| (s.as_str(), stage == Some(i))).collect();
        layers.extend(self.body_intact.iter().map(|s| (s.as_str(), !damaged)));
        layers.extend(self.body_damaged.iter().map(|s| (s.as_str(), damaged)));
        game.set_animation_sprite_visibility(id, &layers)
    }
}

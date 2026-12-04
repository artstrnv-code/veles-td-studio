//! Scene lifecycle and project-defined rules, independent of graphics and ECS.
use std::collections::BTreeMap;
use serde::Deserialize;
use crate::{GameError, GameTick, levels::WaveSource, resources::ResourceBank,
    timers::{TimerBank, TimerMode, duration_ticks}};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SceneStatus { Running, Paused, Victory, Defeat }
impl SceneStatus {
    pub fn as_str(self) -> &'static str {
        match self { Self::Running => "running", Self::Paused => "paused", Self::Victory => "victory", Self::Defeat => "defeat" }
    }
    pub fn finished(self) -> bool { matches!(self, Self::Victory | Self::Defeat) }
}

/// Every inner group is AND; the outer list is OR. Empty rules never finish a scene.
#[derive(Clone, Debug, Default, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SceneRules {
    #[serde(default)] pub victory: Vec<Vec<RuleCondition>>,
    #[serde(default)] pub defeat: Vec<Vec<RuleCondition>>,
}
#[derive(Clone, Debug, Deserialize, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RuleCondition {
    Flag { key: String, value: bool },
    ElapsedTicks { at_least: u64 },
    ResourceAtLeast { key: String, amount: u64 },
    /// The authored spawn schedule is exhausted (or absent).
    NoPendingSpawns,
    /// Count actors of a faction, optionally waiting for dead actors to despawn.
    FactionCountAtMost { faction: String, count: usize, #[serde(default)] include_dead: bool },
    /// Inclusive left boundary; dead actors and projectiles never trigger it.
    FactionAtOrLeftOf { faction: String, x: f32 },
}
fn key_valid(key: &str) -> Result<(), GameError> {
    if key.trim().is_empty() || key.len() > 128 {
        Err(GameError::InvalidCommand("invalid scene key".into()))
    } else { Ok(()) }
}
impl SceneRules {
    fn validate(&self) -> Result<(), GameError> {
        for group in self.victory.iter().chain(&self.defeat) {
            if group.is_empty() { return Err(GameError::InvalidContent("empty scene rule group".into())); }
            for condition in group {
                match condition {
                    RuleCondition::Flag { key, .. } | RuleCondition::ResourceAtLeast { key, .. } => key_valid(key)?,
                    RuleCondition::ElapsedTicks { .. } | RuleCondition::NoPendingSpawns => {},
                    RuleCondition::FactionCountAtMost { faction, .. } => key_valid(faction)?,
                    RuleCondition::FactionAtOrLeftOf { faction, x } => {
                        key_valid(faction)?;
                        if !x.is_finite() { return Err(GameError::InvalidContent("non-finite scene boundary".into())); }
                    },
                }
            }
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SceneObject {
    pub definition: String, pub x: f32, pub y: f32,
    /// Optional logical occupancy; old free-standing objects are unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement_layer: Option<String>,
}
#[derive(Clone, Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SceneResource { pub initial: u64, pub capacity: u64 }
#[derive(Clone, Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SceneTimer { pub seconds: f64, #[serde(default)] pub repeat: bool }
#[derive(Clone, Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SceneSource {
    pub id: String,
    #[serde(default)] pub placement: Option<crate::placement::GridDefinition>,
    #[serde(default)] pub objects: Vec<SceneObject>,
    #[serde(default)] pub waves: Vec<WaveSource>,
    #[serde(default)] pub flags: BTreeMap<String, bool>,
    #[serde(default)] pub resources: BTreeMap<String, SceneResource>,
    #[serde(default)] pub timers: BTreeMap<String, SceneTimer>,
    #[serde(default)] pub rules: SceneRules,
}
impl SceneSource {
    pub fn from_toml(source: &str) -> Result<Self, GameError> {
        toml::from_str(source).map_err(|e| GameError::InvalidContent(e.to_string()))
    }
}

/// Commands shared by Rust and Lua. No ECS object handle is required.
#[derive(Clone, Debug)]
pub enum SceneCommand {
    Pause(bool), Finish { victory: bool }, SetFlag { key: String, value: bool },
    DefineResource { key: String, initial: u64, capacity: u64 },
    CreditResource { key: String, amount: u64 }, SpendResource { key: String, amount: u64 },
    StartTimer { key: String, seconds: f64, repeat: bool },
    CancelTimer { key: String }, PauseTimer { key: String, paused: bool }, RestartTimer { key: String },
}
impl SceneCommand {
    pub fn validate(&self) -> Result<(), GameError> {
        match self {
            Self::Pause(_) | Self::Finish { .. } => Ok(()),
            Self::SetFlag { key, .. } | Self::CreditResource { key, .. } | Self::SpendResource { key, .. }
            | Self::CancelTimer { key } | Self::PauseTimer { key, .. } | Self::RestartTimer { key } => key_valid(key),
            Self::DefineResource { key, initial, capacity } => {
                key_valid(key)?;
                if initial > capacity { return Err(GameError::InvalidCommand("initial resource exceeds capacity".into())); }
                Ok(())
            },
            Self::StartTimer { key, seconds, .. } => {
                key_valid(key)?;
                if !seconds.is_finite() || *seconds <= 0. { return Err(GameError::InvalidCommand("invalid timer duration".into())); }
                Ok(())
            },
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SceneRuntime {
    id: String, status: SceneStatus, ticks: u64, tick: GameTick,
    rules: SceneRules, flags: BTreeMap<String, bool>,
    resources: ResourceBank, timers: TimerBank,
}
impl SceneRuntime {
    pub(crate) fn valid(&self, tick: GameTick) -> bool {
        self.tick.hertz() == tick.hertz() && key_valid(&self.id).is_ok() && self.rules.validate().is_ok()
            && self.flags.keys().all(|k| key_valid(k).is_ok()) && self.resources.valid() && self.timers.valid()
    }
    pub fn new(id: impl Into<String>, tick: GameTick, rules: SceneRules) -> Result<Self, GameError> {
        let id = id.into(); key_valid(&id)?; rules.validate()?;
        Ok(Self { id, status: SceneStatus::Running, ticks: 0, tick, rules,
            flags: BTreeMap::new(), resources: ResourceBank::default(), timers: TimerBank::default() })
    }
    pub fn from_source(source: &SceneSource, tick: GameTick) -> Result<Self, GameError> {
        let mut scene = Self::new(source.id.clone(), tick, source.rules.clone())?;
        for (key, value) in &source.flags { scene.set_flag(key, *value)?; }
        for (key, r) in &source.resources {
            key_valid(key)?; scene.resources.define(key, r.initial, r.capacity)?;
        }
        for (key, t) in &source.timers {
            key_valid(key)?;
            scene.timers.start(key, duration_ticks(t.seconds, tick)?, if t.repeat { TimerMode::Repeat } else { TimerMode::Once })?;
        }
        Ok(scene)
    }
    pub fn id(&self) -> &str { &self.id }
    pub fn status(&self) -> SceneStatus { self.status }
    pub fn ticks(&self) -> u64 { self.ticks }
    pub fn tick_hz(&self) -> u32 { self.tick.hertz() }
    pub fn elapsed_seconds(&self) -> f64 { self.ticks as f64 / f64::from(self.tick.hertz()) }
    pub fn flag(&self, key: &str) -> Option<bool> { self.flags.get(key).copied() }
    pub fn flags(&self) -> &BTreeMap<String, bool> { &self.flags }
    pub fn resources(&self) -> &ResourceBank { &self.resources }
    pub fn resources_mut(&mut self) -> &mut ResourceBank { &mut self.resources }
    pub fn timers(&self) -> &TimerBank { &self.timers }
    pub fn timers_mut(&mut self) -> &mut TimerBank { &mut self.timers }
    pub fn set_flag(&mut self, key: &str, value: bool) -> Result<(), GameError> {
        key_valid(key)?; self.flags.insert(key.into(), value); Ok(())
    }
    pub fn set_paused(&mut self, paused: bool) {
        if !self.status.finished() { self.status = if paused { SceneStatus::Paused } else { SceneStatus::Running }; }
    }
    pub fn finish(&mut self, victory: bool) {
        if !self.status.finished() { self.status = if victory { SceneStatus::Victory } else { SceneStatus::Defeat }; }
    }
    /// Advance time once, returning expired timer keys. No time passes while paused or finished.
    pub fn tick(&mut self) -> Vec<String> {
        if self.status != SceneStatus::Running { return Vec::new(); }
        self.ticks = self.ticks.saturating_add(1);
        self.timers.tick()
    }
    fn matches(&self, condition: &RuleCondition, world: &impl Fn(&RuleCondition) -> bool) -> bool {
        match condition {
            RuleCondition::Flag { key, value } => self.flag(key) == Some(*value),
            RuleCondition::ElapsedTicks { at_least } => self.ticks >= *at_least,
            RuleCondition::ResourceAtLeast { key, amount } => self.resources.balance(key).is_ok_and(|r| r.amount >= *amount),
            other => world(other),
        }
    }
    /// Pure evaluation lets Game supply world queries without copying ECS state.
    /// Defeat wins simultaneous ties. No world queries are made for local rules.
    pub(crate) fn outcome_with(&self, world: impl Fn(&RuleCondition) -> bool) -> Option<bool> {
        if self.status != SceneStatus::Running { return None; }
        let any = |groups: &[Vec<RuleCondition>]| groups.iter().any(|group| group.iter().all(|c| self.matches(c, &world)));
        if any(&self.rules.defeat) { Some(false) }
        else if any(&self.rules.victory) { Some(true) }
        else { None }
    }
    /// Standalone evaluation supports only scene-local conditions. Game supplies
    /// the timeline and actor queries when it evaluates a running world.
    pub fn evaluate(&mut self) {
        if let Some(victory) = self.outcome_with(|_| false) { self.finish(victory); }
    }
    pub fn apply(&mut self, command: SceneCommand) -> Result<(), GameError> {
        command.validate()?;
        match command {
            SceneCommand::Pause(paused) => self.set_paused(paused),
            SceneCommand::Finish { victory } => self.finish(victory),
            SceneCommand::SetFlag { key, value } => self.set_flag(&key, value)?,
            SceneCommand::DefineResource { key, initial, capacity } => self.resources.define(&key, initial, capacity)?,
            SceneCommand::CreditResource { key, amount } => { self.resources.credit(&key, amount)?; },
            SceneCommand::SpendResource { key, amount } => {
                if !self.resources.spend(&key, amount)? { return Err(GameError::InvalidCommand(format!("insufficient scene resource: {key}"))); }
            },
            SceneCommand::StartTimer { key, seconds, repeat } => self.timers.start(&key, duration_ticks(seconds, self.tick)?, if repeat { TimerMode::Repeat } else { TimerMode::Once })?,
            SceneCommand::CancelTimer { key } => if !self.timers.cancel(&key) { return Err(missing_timer(&key)); },
            SceneCommand::PauseTimer { key, paused } => if !self.timers.set_paused(&key, paused) { return Err(missing_timer(&key)); },
            SceneCommand::RestartTimer { key } => if !self.timers.restart(&key) { return Err(missing_timer(&key)); },
        }
        Ok(())
    }
}
fn missing_timer(key: &str) -> GameError { GameError::InvalidCommand(format!("unknown scene timer: {key}")) }

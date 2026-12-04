//! Detached, read-only snapshots for editors and CLI hosts. No ECS handles escape.
use super::*;
use crate::{diagnostics::{ProfileReport, TickStage}, resources::ResourceBalance};
use serde::Serialize;
use std::time::Instant;

#[derive(Clone, Debug, Serialize)]
pub struct RuntimeSnapshot {
    pub scene: String,
    pub status: SceneStatus,
    pub tick_hz: u32,
    pub tick: u64,
    pub scene_ticks: u64,
    pub objects: usize,
    pub active_objects: usize,
    pub dead_objects: usize,
    pub projectiles: usize,
    pub colliders: usize,
    pub animations: usize,
    pub placed_objects: usize,
    pub pending_events: usize,
    pub pending_animation_events: usize,
    pub resources: BTreeMap<String, ResourceBalance>,
    pub timers: usize,
}

/// Single object inspection; missing IDs return None, not an empty record.
#[derive(Clone, Debug, Serialize)]
pub struct ObjectSnapshot {
    pub id: ObjectId,
    pub definition: Option<String>,
    pub lifecycle: LifecycleState,
    pub position: Option<WorldPosition>,
    pub faction: Option<String>,
    pub health: Option<f32>,
    pub max_health: Option<f32>,
    pub parent: Option<ObjectId>,
    pub projectile: bool,
}

impl Game {
    pub fn object_snapshot(&self, id: ObjectId) -> Option<ObjectSnapshot> {
        if !self.contains(id) { return None; }
        Some(ObjectSnapshot {
            id, definition: self.definition_id_of(id).map(str::to_owned),
            lifecycle: self.lifecycle_state(id), position: self.position(id),
            faction: self.faction(id).map(str::to_owned), health: self.health(id),
            max_health: self.max_health(id), parent: self.parent(id), projectile: self.is_projectile(id),
        })
    }
    /// Stable ordering by public ID; includes dead objects and projectiles.
    pub fn object_snapshots(&self) -> Vec<ObjectSnapshot> {
        let mut ids: Vec<_> = self.entities.keys().copied().collect();
        ids.sort_unstable_by_key(|id| id.0);
        ids.into_iter().filter_map(|id| self.object_snapshot(id)).collect()
    }

    /// Enable starts a fresh measurement window; disable discards measurements.
    pub fn set_profiling(&mut self, enabled: bool) {
        self.profile = enabled.then(ProfileReport::default);
    }
    pub fn profile_report(&self) -> Option<&ProfileReport> { self.profile.as_ref() }
    pub fn reset_profile(&mut self) {
        if self.profile.is_some() { self.set_profiling(true); }
    }
    pub(super) fn profile_start(&self) -> Option<Instant> {
        self.profile.as_ref().map(|_| Instant::now())
    }
    pub(super) fn profile_stage(&mut self, stage: TickStage, start: Option<Instant>) {
        if let (Some(report), Some(start)) = (&mut self.profile, start) {
            report.record(stage, start);
        }
    }
    pub(super) fn profile_lua<T>(&mut self, run: impl FnOnce(&mut Self) -> Result<T, GameError>) -> Result<T, GameError> {
        let start = self.profile_start();
        let result = run(self);
        self.profile_stage(TickStage::LuaDispatch, start);
        if result.is_err() {
            if let Some(report) = &mut self.profile { report.lua_errors = report.lua_errors.saturating_add(1); }
        }
        result
    }
    pub(super) fn profile_script_faults(&mut self, count: usize) {
        if let Some(report) = &mut self.profile {
            report.lua_faults = report.lua_faults.saturating_add(count as u64);
        }
    }
    /// Explicit inspection only; does not drain events or advance the simulation.
    pub fn runtime_snapshot(&self) -> RuntimeSnapshot {
        let (mut dead, mut projectiles, mut colliders, mut animations) = (0, 0, 0, 0);
        for &entity in self.entities.values() {
            dead += self.world.get::<Health>(entity).is_some_and(|hp| hp.current <= 0.) as usize;
            projectiles += self.world.get::<Projectile>(entity).is_some() as usize;
            colliders += self.world.get::<Collider>(entity).is_some() as usize;
            animations += self.world.get::<AnimationComponent>(entity).is_some() as usize;
        }
        RuntimeSnapshot {
            scene: self.scene.id().into(), status: self.scene.status(), tick_hz: self.tick.hertz(),
            tick: self.tick_index, scene_ticks: self.scene.ticks(), objects: self.entities.len(),
            active_objects: self.entities.len() - dead, dead_objects: dead, projectiles, colliders, animations,
            placed_objects: self.placement.as_ref().map_or(0, |g| g.iter().count()),
            pending_events: self.events.len(), pending_animation_events: self.animation_events.len(),
            resources: self.scene.resources().iter().map(|(k,v)| (k.to_owned(),v)).collect(),
            timers: self.scene.timers().iter().count(),
        }
    }
}

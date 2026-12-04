//! Single cleanup boundary for ECS-owned runtime state. Death is not despawn:
//! dead actors retain their transform and animation for presentation.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleState { Missing, Active, Dead }

impl Game {
    /// Objects without health (e.g. projectiles) are active until despawned.
    pub fn lifecycle_state(&self, id: ObjectId) -> LifecycleState {
        if !self.contains(id) { LifecycleState::Missing }
        else if self.health(id).is_some_and(|hp| hp <= 0.) { LifecycleState::Dead }
        else { LifecycleState::Active }
    }
    pub fn active_objects(&self) -> Vec<ObjectId> {
        let mut ids: Vec<_> = self.entities.keys().copied()
            .filter(|&id| self.lifecycle_state(id) == LifecycleState::Active).collect();
        ids.sort_by_key(|id| id.0);
        ids
    }
    fn release_interactions(&mut self, id: ObjectId) {
        if let Some(grid) = &mut self.placement { grid.remove(id); }
        self.contacts.remove(id, &mut self.events);
        self.interactions.remove(&id.0);
    }
    pub(super) fn on_death(&mut self, id: ObjectId) {
        self.events.push(GameEvent::Died(id));
        self.release_interactions(id);
    }
    pub(super) fn remove_entity_state(&mut self, id: ObjectId, entity: Entity) {
        self.release_interactions(id);
        self.entities.remove(&id);
        self.script_state.remove(&id.0);
        self.paths.remove(&id);
        self.animation_controllers.remove(&id);
        self.target_predicates.remove(&id);
        self.lua_target_predicates.remove(&id);
        // Already emitted animation/game events remain in the event queues.
        self.world.despawn(entity);
        self.events.push(GameEvent::Despawned(id));
    }
}

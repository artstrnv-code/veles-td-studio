//! Versioned, renderer-independent checkpoint of the Game-owned simulation.
//! ECS handles are reconstructed; public ObjectIds and the random stream are retained.
use super::*;
use crate::content::Definition;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const FORMAT: u32 = 4;
const MAX_BYTES: usize = 128 * 1024 * 1024;
fn invalid(message: impl Into<String>) -> GameError {
    GameError::InvalidContent(format!("checkpoint: {}", message.into()))
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Checkpoint {
    version: u32,
    tick: GameTick,
    next_id: u64,
    tick_index: u64,
    accumulated_seconds: f64,
    definitions: Vec<Definition>,
    scene: SceneRuntime,
    scene_source: Option<SceneSource>,
    #[serde(default)] project_adapter: bool,
    timeline: Option<LevelTimeline>,
    relations: Vec<(String, String, bool)>,
    contacts: ContactTracker,
    #[serde(default)] placement: Option<crate::placement::PlacementSnapshot>,
    #[serde(default)] interactions: BTreeMap<u64, BTreeMap<String, crate::interactions::InteractionSpec>>,
    #[serde(default)] script_state: crate::script_state::ScriptState,
    events: Vec<GameEvent>,
    animation_events: Vec<AnimationDomainEvent>,
    objects: Vec<ObjectState>,
}

#[derive(Serialize, Deserialize)]
struct InstanceState { authored: Definition, formula: FormulaState }

// Declare the complete ECS component inventory in one place, used for both
// capture and restoration. Missing components stay missing (e.g. projectiles).
macro_rules! object_state {
    ($($field:ident: $ty:ty),+ $(,)?) => {
        #[derive(Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        struct ObjectState {
            id: ObjectId,
            definition_key: Option<usize>,
            instance: Option<InstanceState>,
            animation: Option<AnimationPlayer>,
            draw_list: Option<Vec<crate::animation::DrawSprite>>,
            controller: Option<AnimationStateController>,
            path: Option<WaypointPath>,
            lua_predicate: Option<String>,
            $( $field: Option<$ty>, )+
        }
        impl ObjectState {
            fn capture(game: &Game, id: ObjectId, entity: Entity) -> Result<Self, GameError> {
                let w = &game.world;
                let identity = w.get::<Identity>(entity).ok_or_else(|| invalid("missing identity"))?;
                Ok(Self {
                    id,
                    definition_key: (identity.definition_key != usize::MAX).then_some(identity.definition_key),
                    instance: w.get::<InstanceData>(entity).map(|x| InstanceState { authored: x.authored.clone(), formula: x.formula.clone() }),
                    animation: w.get::<AnimationComponent>(entity).map(|x| x.0.clone()),
                    draw_list: w.get::<AnimationDrawList>(entity).map(|x| x.0.clone()),
                    controller: game.animation_controllers.get(&id).cloned(),
                    path: game.paths.get(&id).cloned(),
                    lua_predicate: game.lua_target_predicates.get(&id).cloned(),
                    $( $field: w.get::<$ty>(entity).cloned(), )+
                })
            }
            fn install(self, game: &mut Game) -> Result<(), GameError> {
                let id = self.id;
                let mut entity = game.world.spawn(Identity { public_id: id, definition_key: self.definition_key.unwrap_or(usize::MAX) });
                if let Some(instance) = self.instance {
                    let definition = Arc::new(PreparedDefinition::compile(&instance.authored)?);
                    entity.insert(InstanceData { authored: instance.authored, formula: instance.formula, definition });
                }
                if let Some(animation) = self.animation {
                    entity.insert((AnimationComponent(animation), AnimationDrawList(self.draw_list.unwrap_or_default())));
                }
                $( if let Some(value) = self.$field { entity.insert(value); } )+
                let handle = entity.id();
                game.entities.insert(id, handle);
                if let Some(value) = self.controller { game.animation_controllers.insert(id, value); }
                if let Some(value) = self.path { game.paths.insert(id, value); }
                if let Some(value) = self.lua_predicate { game.lua_target_predicates.insert(id, value); }
                Ok(())
            }
        }
    };
}
object_state! {
    position: WorldPosition, local: LocalTransform, parent: ParentId, parent_policy: OnParentRemoved,
    faction: Faction, health: Health, attack: Attack, velocity: Velocity, resistance: Resistance,
    speed_effects: SpeedEffects, abilities: AbilitySlots, statuses: StatusEffects, resources: ResourceBank,
    weapon: Weapon, attack_driver: AttackDriver, projectile: Projectile, sine: SineTrajectory, lane: CombatLane, armor: Armor,
    direction: MoveDirection, acceleration: Acceleration, collider: Collider, collider_offset: ColliderOffset,
    collision_filter: CollisionFilter, targeting: TargetingProfile,
}

impl ObjectState {
    fn validate(&self, defs: &DefinitionRegistry, tick: GameTick) -> Result<(), GameError> {
        let actor = self.instance.is_some();
        let actor_components = [self.health.is_some(), self.attack.is_some(), self.velocity.is_some(), self.resistance.is_some(),
            self.speed_effects.is_some(), self.abilities.is_some(), self.statuses.is_some(), self.resources.is_some(), self.direction.is_some()];
        if self.position.is_none() || self.local.is_none() || self.parent_policy.is_none() || self.faction.is_none()
            || actor == self.projectile.is_some() || actor != self.definition_key.is_some()
            || (actor && actor_components.iter().any(|&v| !v)) {
            return Err(invalid("missing required object components"));
        }
        if self.position.is_some_and(|p| !p.x.is_finite() || !p.y.is_finite())
            || self.local.is_some_and(|p| [p.x,p.y,p.rotation,p.scale_x,p.scale_y].iter().any(|x| !x.is_finite()))
            || self.health.as_ref().is_some_and(|h| !h.current.is_finite() || !h.max.is_finite() || h.current < 0. || h.max < h.current)
            || self.velocity.as_ref().is_some_and(|v| !v.units_per_second.is_finite())
            || self.attack.as_ref().is_some_and(|a| !a.damage.is_finite())
            || self.armor.as_ref().is_some_and(|a| a.key.trim().is_empty() || !a.current.is_finite() || !a.max.is_finite() || a.current < 0. || a.max <= 0. || a.current > a.max)
            || self.projectile.as_ref().is_some_and(|p| [p.direction_x,p.direction_y,p.speed,p.radius,p.remaining_seconds,p.damage].iter().any(|x| !x.is_finite())
                || p.speed <= 0. || p.radius < 0. || p.remaining_seconds <= 0. || p.damage < 0.) {
            return Err(invalid("invalid numeric object state"));
        }
        if let (Some(key), Some(instance)) = (self.definition_key, &self.instance) {
            if defs.get(key).is_none_or(|d| d.id != instance.authored.id) { return Err(invalid("definition identity mismatch")); }
            let prepared = PreparedDefinition::compile(&instance.authored)?;
            if !instance.formula.valid(&prepared) { return Err(invalid("invalid formula state")); }
        }
        if self.resources.as_ref().is_some_and(|r| !r.valid())
            || self.abilities.as_ref().is_some_and(|a| !a.valid(tick))
            || self.statuses.as_ref().is_some_and(|s| s.periodic.values().any(|p| p.interval_ticks == 0 || p.remaining_ticks == 0 || p.until_next_tick == 0 || p.until_next_tick > p.interval_ticks))
            || self.collider.is_some_and(|c| !c.valid())
            || self.weapon.as_ref().is_some_and(|w| w.spec.validate().is_err())
            || self.targeting.as_ref().is_some_and(|t| t.validate().is_err())
            || self.path.as_ref().is_some_and(|p| p.points.is_empty() || p.points.len() > 100_000 || p.next > p.points.len() || (!p.finished && p.next == p.points.len())) {
            return Err(invalid("invalid component state"));
        }
        if self.attack_driver.is_some() && (!actor || self.weapon.is_some() || self.animation.is_none()) {
            return Err(invalid("invalid animation attack ownership"));
        }
        if self.animation.is_some() != self.draw_list.is_some() { return Err(invalid("incomplete animation state")); }
        if let Some(a) = &self.animation {
            a.validate_checkpoint().map_err(invalid)?;
        }
        if self.controller.as_ref().is_some_and(|c| self.animation.as_ref().is_none_or(|a| !c.valid(&a.asset))) {
            return Err(invalid("invalid animation controller"));
        }
        Ok(())
    }
}

impl Game {
    /// Capture an idle tick boundary, including undrained events. No external Lua
    /// VM, host-side closure or UI state is captured. Host closures are rejected.
    pub fn save_checkpoint(&self) -> Result<String, GameError> {
        if !self.target_predicates.is_empty() { return Err(invalid("host targeting closures cannot be serialized")); }
        let mut ids: Vec<_> = self.entities.keys().copied().collect();
        ids.sort_by_key(|id| id.0);
        let objects = ids.into_iter().map(|id| ObjectState::capture(self, id, self.entities[&id])).collect::<Result<Vec<_>, _>>()?;
        for object in &objects { object.validate(&self.definitions, self.tick)?; }
        let checkpoint = Checkpoint { version: FORMAT, tick: self.tick, next_id: self.next_id, tick_index: self.tick_index,
            accumulated_seconds: self.accumulated_seconds, definitions: self.definitions.authored().to_vec(), scene: self.scene.clone(),
            scene_source: self.scene_source.clone(), project_adapter: self.project_adapter, timeline: self.timeline.clone(), relations: self.relations.snapshot(),
            contacts: self.contacts.clone(), placement: self.placement.as_ref().map(|g| g.snapshot()), interactions: self.interactions.clone(), script_state: self.script_state.clone(), events: self.events.clone(), animation_events: self.animation_events.clone(), objects };
        let json = serde_json::to_string(&checkpoint).map_err(|e| invalid(e.to_string()))?;
        if json.len() > MAX_BYTES { return Err(invalid("size limit exceeded")); }
        // JSON encodes non-finite floats as null; reject non-roundtrippable state.
        serde_json::from_str::<Checkpoint>(&json).map_err(|e| invalid(e.to_string()))?;
        Ok(json)
    }

    /// Restore a trusted, local checkpoint into a fresh Game. Does not replay spawn
    /// callbacks or recompute randomness. Host must recreate external Lua bindings.
    pub fn from_checkpoint(json: &str) -> Result<Self, GameError> {
        if json.len() > MAX_BYTES { return Err(invalid("size limit exceeded")); }
        let save: Checkpoint = serde_json::from_str(json).map_err(|e| invalid(e.to_string()))?;
        if !matches!(save.version, 1 | 2 | 3 | FORMAT) { return Err(invalid("unsupported format version")); }
        if save.next_id == 0 || save.next_id == u64::MAX || save.tick_index == u64::MAX || !save.accumulated_seconds.is_finite() || save.accumulated_seconds < 0. || !save.scene.valid(save.tick) {
            return Err(invalid("invalid clock or scene"));
        }
        let mut game = Game::new_neutral(save.tick);
        for definition in save.definitions { game.definitions.add_definition(definition)?; }
        if save.timeline.as_ref().is_some_and(|t| !t.valid(&game.definitions)) { return Err(invalid("invalid wave cursor")); }
        if save.project_adapter && (save.scene_source.is_some() || save.timeline.as_ref().is_none_or(|t|
            t.id != save.scene.id() || t.elapsed_ticks() != save.scene.ticks()) || save.tick_index != save.scene.ticks()) {
            return Err(invalid("invalid project adapter runtime"));
        }
        if let Some(source) = &save.scene_source {
            SceneRuntime::from_source(source, save.tick)?;
            if let Some(grid) = &source.placement {
                grid.build().map_err(|e| invalid(e.to_string()))?;
                if save.placement.is_none() { return Err(invalid("missing authored placement grid")); }
            }
            if source.id != save.scene.id() { return Err(invalid("scene source mismatch")); }
        }
        let mut parents = BTreeMap::new();
        for object in &save.objects {
            if object.id.0 == 0 || object.id.0 >= save.next_id || parents.insert(object.id.0, object.parent.map(|p| p.0.0)).is_some() {
                return Err(invalid("invalid or duplicate object id"));
            }
            object.validate(&game.definitions, save.tick)?;
        }
        // Validate every parent chain before any ECS installation. Avoid cycles and
        // unbounded recursion in subsequent transform/despawn operations.
        for &id in parents.keys() {
            let mut seen = BTreeSet::new();
            let mut current = Some(id);
            while let Some(key) = current {
                if !seen.insert(key) || seen.len() > 1024 { return Err(invalid("cyclic or too deep parent hierarchy")); }
                current = *parents.get(&key).ok_or_else(|| invalid("missing parent"))?;
            }
        }
        if !save.contacts.valid(|id| parents.contains_key(&id.0)) { return Err(invalid("invalid collision contacts")); }
        game.next_id = save.next_id;
        game.tick_index = save.tick_index;
        game.accumulated_seconds = save.accumulated_seconds;
        game.scene = save.scene;
        game.scene_source = save.scene_source;
        game.project_adapter = save.project_adapter;
        game.timeline = save.timeline;
        game.relations = FactionRelations::default();
        for (a,b,allowed) in save.relations { game.relations.set(&a,&b,allowed); }
        game.contacts = save.contacts;
        game.events = save.events;
        game.animation_events = save.animation_events;
        for object in save.objects { object.install(&mut game)?; }
        if let Some(snapshot) = save.placement {
            let grid = crate::placement::PlacementGrid::from_snapshot(snapshot).map_err(|e| invalid(e.to_string()))?;
            game.install_placement(grid).map_err(|e| invalid(e.to_string()))?;
        }
        // Rebuild project state through the same validation as live commands.
        for (id, actions) in save.interactions {
            if actions.is_empty() || game.lifecycle_state(ObjectId(id)) != LifecycleState::Active { return Err(invalid("invalid interaction owner")); }
            for (key, spec) in actions { game.configure_interaction(ObjectId(id), &key, spec)?; }
        }
        for (id, values) in save.script_state {
            if values.is_empty() || values.len() > crate::script_state::MAX_STATE_KEYS || (id != 0 && !game.contains(ObjectId(id))) {
                return Err(invalid("invalid script state scope"));
            }
            let scope = (id != 0).then_some(ObjectId(id));
            for (key, value) in values { game.set_script_value(scope, &key, value)?; }
        }
        // Older snapshots permitted contacts with dead actors. Normalize them
        // once on migration; current snapshots must obey the new invariant.
        if save.version == 1 {
            let mut dead: Vec<_> = game.entities.keys().copied()
                .filter(|&id| game.lifecycle_state(id) == LifecycleState::Dead).collect();
            dead.sort_by_key(|id| id.0);
            for id in dead { game.contacts.remove(id, &mut game.events); }
        } else if !game.contacts.valid(|id| game.lifecycle_state(id) == LifecycleState::Active) {
            return Err(invalid("contact references inactive object"));
        }
        Ok(game)
    }

    /// Atomic replacement: decoding or validation failure leaves self untouched.
    /// Successful restore replaces the public ID namespace with that of the save.
    pub fn restore_checkpoint(&mut self, json: &str) -> Result<(), GameError> {
        let mut staged = Self::from_checkpoint(json)?;
        // Catalog is project configuration, not runtime state.
        staged.spawn_animations = self.spawn_animations.clone();
        staged.set_profiling(self.profile.is_some());
        *self = staged;
        Ok(())
    }
}

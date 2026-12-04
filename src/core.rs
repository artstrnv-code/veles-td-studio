//! ECS simulation core. Authoring data is baked on load; per-entity state is compact.
use crate::{
    abilities::{AbilitySlots, AbilitySpec, AbilityReadiness},
    collision::{ColliderSnapshot, CollisionFilter, ContactTracker},
    resources::ResourceBank,
    spatial::{Bounds, SpatialIndex},
    animation::{AnimationAsset, AnimationPlayer},
    animation_controller::AnimationStateController,
    animation_ecs::{AnimationComponent, AnimationDomainEvent, AnimationDrawList, animation_tick},
    api::{GameApi, GameCommand, GameError, ObjectId},
    combat::{Projectile, SineTrajectory, Weapon, WeaponSpec, segment_aabb_t},
    content::{DefinitionRegistry, PreparedDefinition},
    formula_runtime::FormulaState,
    foundation::{
        Acceleration, Collider, ColliderOffset, Faction, FactionRelations, GameEvent, LocalTransform,
        MoveDirection, OnParentRemoved, ParentId, distance_squared,
    },
    levels::{LevelTimeline, LevelSource, SpawnEvent},
    scenes::{SceneRuntime, SceneRules, SceneStatus, SceneSource, SceneCommand, RuleCondition},
    equipment::Armor,
    movement::{Waypoint, WaypointPath},
    status::{PeriodicDamage, StatusEffects, seconds_to_ticks},
    targeting::{TargetCandidate, TargetingProfile, forward_projection, sort_candidates},
};
use bevy_ecs::prelude::*;
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

#[derive(Component, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct WorldPosition {
    pub x: f32,
    pub y: f32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GridPosition {
    pub column: i32,
    pub row: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct GridGeometry {
    pub origin_x: f32,
    pub origin_y: f32,
    pub step_x: f32,
    pub step_y: f32,
}
impl GridGeometry {
    pub fn to_world(&self, cell: GridPosition) -> WorldPosition {
        WorldPosition {
            x: self.origin_x + cell.column as f32 * self.step_x,
            y: self.origin_y + cell.row as f32 * self.step_y,
        }
    }
    pub fn nearest_cell(&self, point: WorldPosition) -> GridPosition {
        GridPosition {
            column: ((point.x - self.origin_x) / self.step_x).round() as i32,
            row: ((point.y - self.origin_y) / self.step_y).round() as i32,
        }
    }
}
/// Optional logical lane, independent of sprite coordinates. A projectile
/// snapshots its owner's lane at launch; untagged projectiles keep free-form physics.
#[derive(Component, Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
struct CombatLane(i32);

#[derive(Component, Debug)]
pub struct Identity {
    pub public_id: ObjectId,
    pub definition_key: usize,
}
#[derive(Component, Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}
#[derive(Component, Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct Attack {
    pub damage: f32,
}
#[derive(Component, Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct Velocity {
    pub units_per_second: f32,
}
#[derive(Component, Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct Resistance {
    pub by_kind: BTreeMap<String, f32>,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SpeedEffect {
    pub key: String,
    pub multiplier: f32,
    pub remaining_seconds: f32,
}
#[derive(Component, Default, Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct SpeedEffects {
    pub active: Vec<SpeedEffect>,
}
#[derive(Component, Debug)]
struct InstanceData {
    // Preserve the authored revision even if the registry is hot-reloaded.
    authored: crate::content::Definition,
    definition: Arc<PreparedDefinition>,
    formula: FormulaState,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum GameTick {
    Hz30,
    Hz60,
}
impl GameTick {
    pub fn hertz(self) -> u32 {
        match self {
            Self::Hz30 => 30,
            Self::Hz60 => 60,
        }
    }
    pub fn seconds(self) -> f32 {
        match self {
            Self::Hz30 => 1.0 / 30.0,
            Self::Hz60 => 1.0 / 60.0,
        }
    }
}

mod checkpoint;
mod inspection;
pub use inspection::{ObjectSnapshot, RuntimeSnapshot};
use crate::diagnostics::{ProfileReport, TickStage};
mod lifecycle;
mod placement_runtime;
mod project_runtime;
pub use lifecycle::LifecycleState;

/// Extension points of the same fixed tick: setup before movement and project
/// rules after animation/timers, but before final scene rule evaluation.
#[cfg_attr(not(feature = "td-toolkit"), allow(dead_code))]
pub(crate) enum TickPhase<'a> {
    Before(&'a [(ObjectId, SpawnEvent)]),
    After(&'a [String]),
}

#[derive(Component, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
enum AttackDriver { Animation }

pub struct Game {
    pub definitions: DefinitionRegistry,
    world: World,
    entities: HashMap<ObjectId, Entity>,
    next_id: u64,
    tick: GameTick,
    timeline: Option<LevelTimeline>,
    scene: SceneRuntime,
    scene_source: Option<SceneSource>,
    project_adapter: bool,
    animation_events: Vec<AnimationDomainEvent>,
    animation_controllers: HashMap<ObjectId, AnimationStateController>,
    // Project asset catalog; existing players retain their own immutable assets.
    spawn_animations: Option<Arc<crate::animation_catalog::AnimationCatalog>>,
    relations: FactionRelations,
    contacts: ContactTracker,
    placement: Option<crate::placement::PlacementGrid>,
    interactions: BTreeMap<u64, BTreeMap<String, crate::interactions::InteractionSpec>>,
    script_state: crate::script_state::ScriptState,
    events: Vec<GameEvent>,
    tick_index: u64,
    accumulated_seconds: f64,
    profile: Option<ProfileReport>,
    /// Optional per-object movement paths; no special Plant/Enemy category.
    paths: HashMap<ObjectId, WaypointPath>,
    /// Optional host-side predicate used by automatic weapon targeting.
    /// It sees a read-only candidate snapshot, never an ECS Entity.
    target_predicates: HashMap<ObjectId, Arc<dyn Fn(&TargetCandidate) -> bool + Send + Sync>>,
    /// Optional named Lua filters, evaluated by `step_with_lua` at a safe tick boundary.
    lua_target_predicates: HashMap<ObjectId, String>,
}
impl Game {
    /// Compatibility defaults when the legacy demo feature is enabled; otherwise neutral.
    pub fn new(tick: GameTick) -> Self {
        #[cfg(feature = "pvz-demo")]
        { Self::with_faction_relations(tick, FactionRelations::pvz_defaults()) }
        #[cfg(not(feature = "pvz-demo"))]
        { Self::new_neutral(tick) }
    }
    /// Create a project-neutral world. Absent directed relations deny damage.
    pub fn new_neutral(tick: GameTick) -> Self {
        Self::with_faction_relations(tick, FactionRelations::default())
    }
    pub fn with_faction_relations(tick: GameTick, relations: FactionRelations) -> Self {
        Self {
            definitions: DefinitionRegistry::default(),
            world: World::new(),
            entities: HashMap::new(),
            next_id: 1,
            tick,
            timeline: None,
            scene: SceneRuntime::new("default", tick, SceneRules::default()).expect("default scene"),
            scene_source: None,
            project_adapter: false,
            animation_events: Vec::new(),
            animation_controllers: HashMap::new(),
            spawn_animations: None,
            relations,
            contacts: ContactTracker::default(),
            placement: None,
            interactions: BTreeMap::new(),
            script_state: BTreeMap::new(),
            events: Vec::new(),
            tick_index: 0,
            accumulated_seconds: 0.0,
            profile: None,
            paths: HashMap::new(),
            target_predicates: HashMap::new(),
            lua_target_predicates: HashMap::new(),
        }
    }
    pub fn scene(&self) -> &SceneRuntime { &self.scene }

    #[cfg(feature = "td-toolkit")]
    pub(crate) fn uses_project_adapter(&self) -> bool { self.project_adapter }

    /// Read the engine-owned wave scheduler without exposing mutable state.
    #[cfg(feature = "td-toolkit")]
    pub(crate) fn timeline(&self) -> Option<&LevelTimeline> {
        self.timeline.as_ref()
    }

    /// Bind a project adapter scene, including legacy checkpoint migration.
    /// Validate the entire runtime before changing any engine-owned state.
    /// Existing entities and placement are retained for checkpoint migration.
    #[cfg(feature = "td-toolkit")]
    pub(crate) fn install_runtime_scene(&mut self, scene: SceneRuntime,
        timeline: LevelTimeline, accumulator: f64) -> Result<(), GameError> {
        if !scene.valid(self.tick) || !timeline.valid(&self.definitions)
            || timeline.id != scene.id() || timeline.elapsed_ticks() != scene.ticks()
            || scene.ticks() != self.tick_index || !accumulator.is_finite() || accumulator < 0. {
            return Err(GameError::InvalidContent("invalid project adapter runtime".into()));
        }
        self.scene = scene;
        self.timeline = Some(timeline);
        self.accumulated_seconds = accumulator;
        self.scene_source = None;
        self.project_adapter = true;
        Ok(())
    }

    /// Report a fresh scene only after the adapter has finished its setup.
    /// Restoring a checkpoint must not emit a second load event.
    #[cfg(feature = "td-toolkit")]
    pub(crate) fn report_scene_loaded(&mut self) {
        self.events.push(GameEvent::SceneLoaded { scene: self.scene.id().into() });
    }

    /// Common catch-up clock for adapters that add phases to the fixed tick.
    #[cfg(feature = "td-toolkit")]
    pub(crate) fn advance_with(&mut self, elapsed: f64, max_steps: u32,
        mut step: impl FnMut(&mut Game) -> Result<(), GameError>) -> Result<u32, GameError> {
        if !elapsed.is_finite() || elapsed < 0. || !(self.accumulated_seconds + elapsed).is_finite() {
            return Err(GameError::InvalidCommand("invalid simulation delta".into()));
        }
        if self.scene.status() != SceneStatus::Running { return Ok(0); }
        self.accumulated_seconds += elapsed;
        let dt = 1. / f64::from(self.tick.hertz());
        let mut count = 0;
        while count < max_steps && self.accumulated_seconds + 1e-10 >= dt
            && self.scene.status() == SceneStatus::Running {
            step(self)?;
            self.accumulated_seconds = (self.accumulated_seconds - dt).max(0.);
            count += 1;
        }
        Ok(count)
    }

    /// Replace the world only after the complete scene has been staged successfully.
    /// Definitions and faction relations survive; public object IDs are never reused.
    pub fn load_scene(&mut self, source: SceneSource) -> Result<(), GameError> {
        let mut staged = Self::with_faction_relations(self.tick, self.relations.clone());
        staged.definitions = self.definitions.clone();
        staged.spawn_animations = self.spawn_animations.clone();
        staged.next_id = self.next_id;
        staged.scene = SceneRuntime::from_source(&source, self.tick)?;
        if let Some(grid) = &source.placement {
            staged.placement = Some(grid.build().map_err(|e| GameError::InvalidContent(e.to_string()))?);
        }
        if !source.waves.is_empty() {
            staged.timeline = Some(LevelTimeline::compile_source(LevelSource {
                id: source.id.clone(), waves: source.waves.clone(),
            }, &staged.definitions, self.tick)?);
        }
        staged.events.push(GameEvent::SceneLoaded { scene: source.id.clone() });
        for actor in &source.objects {
            if !actor.x.is_finite() || !actor.y.is_finite() {
                return Err(GameError::InvalidContent("invalid scene object position".into()));
            }
            let pos = WorldPosition { x: actor.x, y: actor.y };
            if let Some(layer) = &actor.placement_layer {
                let layout = *staged.placement_grid().ok_or_else(|| GameError::InvalidContent("placed scene object requires a grid".into()))?.layout();
                let cell = layout.cell_at(pos.x, pos.y).ok_or_else(|| GameError::InvalidContent("placed scene object outside grid".into()))?;
                let center = layout.center(cell).ok_or_else(|| GameError::InvalidContent("invalid scene cell".into()))?;
                let id = staged.spawn(&actor.definition, center)?;
                staged.place_object(id, layer, crate::placement::Footprint::single(cell))?;
            } else { staged.spawn(&actor.definition, pos)?; }
        }
        staged.process_due_spawns()?;
        staged.scene_source = Some(source);
        staged.set_profiling(self.profile.is_some());
        *self = staged;
        Ok(())
    }
    pub fn load_scene_toml(&mut self, source: &str) -> Result<(), GameError> {
        self.load_scene(SceneSource::from_toml(source)?)
    }
    pub fn restart_scene(&mut self) -> Result<(), GameError> {
        let source = self.scene_source.clone().ok_or_else(|| GameError::InvalidCommand("no authored scene installed".into()))?;
        self.load_scene(source)
    }
    pub fn apply_scene_command(&mut self, command: SceneCommand) -> Result<(), GameError> {
        let before = self.scene.status();
        self.scene.apply(command)?;
        self.report_scene_status(before);
        Ok(())
    }
    /// Project-authored world conditions, independent of the TD demo.
    fn matches_world_rule(&self, condition: &RuleCondition) -> bool {
        match condition {
            RuleCondition::NoPendingSpawns => self.level_pending_spawns().unwrap_or(0) == 0,
            RuleCondition::FactionCountAtMost { faction, count, include_dead } => {
                self.entities.keys().copied().filter(|&id| {
                    !self.is_projectile(id) && self.faction(id) == Some(faction.as_str())
                        && (*include_dead || self.lifecycle_state(id) == LifecycleState::Active)
                }).take(count.saturating_add(1)).count() <= *count
            }
            RuleCondition::FactionAtOrLeftOf { faction, x } => {
                self.entities.keys().copied().any(|id| {
                    !self.is_projectile(id) && self.faction(id) == Some(faction.as_str())
                        && self.lifecycle_state(id) == LifecycleState::Active
                        && self.position(id).is_some_and(|p| p.x <= *x)
                })
            }
            _ => false,
        }
    }
    fn report_scene_status(&mut self, before: SceneStatus) {
        let status = self.scene.status();
        if before != status {
            if status != SceneStatus::Running { self.accumulated_seconds = 0.; }
            self.events.push(GameEvent::SceneStatusChanged { scene: self.scene.id().into(), status });
        }
    }
    /// Install optional automatic animation attachment for future spawns.
    /// Existing objects are not modified. Scene loads retain the catalog.
    pub fn set_spawn_animations(&mut self, catalog: Option<Arc<crate::animation_catalog::AnimationCatalog>>) {
        self.spawn_animations = catalog;
    }
    pub fn spawn(
        &mut self,
        definition_id: &str,
        position: WorldPosition,
    ) -> Result<ObjectId, GameError> {
        let key = self
            .definitions
            .key(definition_id)
            .ok_or_else(|| GameError::UnknownDefinition(definition_id.into()))?;
        self.spawn_key(key, position)
    }
    fn spawn_key(&mut self, key: usize, position: WorldPosition) -> Result<ObjectId, GameError> {
        let definition = Arc::new(
            self.definitions
                .prepared(key)
                .expect("registry invariant")
                .clone(),
        );
        let id = ObjectId(self.next_id);
        let mut formula = FormulaState::new(&definition, id.0 ^ 0x9327_5164);
        formula.initialize(&definition)?;
        let hp = sample_initial(&mut formula, &definition, "hp", definition.stats.hp)?;
        let damage = sample_initial(&mut formula, &definition, "damage", definition.stats.damage)?;
        let speed = sample_initial(&mut formula, &definition, "speed", definition.stats.speed)?;
        let starting_weapon = definition.weapon.clone();
        let starting_targeting = definition.targeting.clone();
        let entity = self
            .world
            .spawn((
                Identity {
                    public_id: id,
                    definition_key: key,
                },
                position,
                LocalTransform::translation(position.x, position.y),
                OnParentRemoved::default(),
                MoveDirection::default(),
                Faction(definition.faction.clone()),
                Health {
                    current: hp,
                    max: hp,
                },
                Attack { damage },
                Velocity {
                    units_per_second: speed,
                },
                Resistance {
                    by_kind: definition.resistances.clone(),
                },
                SpeedEffects::default(),
                AbilitySlots::default(),
                StatusEffects::default(),
                InstanceData {
                    authored: self.definitions.get(key).expect("registry invariant").clone(),
                    definition,
                    formula,
                },
            ))
            .id();
        self.world.entity_mut(entity).insert(ResourceBank::default());
        if let Some(profile) = starting_targeting {
            self.world.entity_mut(entity).insert(profile);
        }
        if let Some(spec) = starting_weapon {
            self.world.entity_mut(entity).insert(Weapon {
                spec,
                remaining_seconds: 0.0,
            });
        }
        self.entities.insert(id, entity);
        self.next_id += 1;
        // Attach before emitting Spawned, so Lua on_spawn sees the player.
        if let Some(catalog) = self.spawn_animations.clone() {
            let name = self.definitions.get(key).expect("registry invariant").id.clone();
            if catalog.contains(&name) {
                if let Err(error) = catalog.attach(self, id, &name) {
                    self.animation_controllers.remove(&id);
                    self.entities.remove(&id);
                    self.world.despawn(entity);
                    return Err(error);
                }
            }
        }
        self.events.push(GameEvent::Spawned(id));
        Ok(id)
    }
    /// Preflight target handles, then apply commands in original order.
    /// This is NOT yet a transactional rollback mechanism for runtime formula errors.
    pub fn apply(&mut self, api: &mut GameApi) -> Result<(), GameError> {
        let commands = api.take_commands();
        for command in &commands {
            if let GameCommand::Scene(scene) = command { scene.validate()?; continue; }
            if let GameCommand::Spawn { definition, x, y } = command {
                if !x.is_finite() || !y.is_finite() { return Err(GameError::InvalidCommand("invalid spawn position".into())); }
                if self.definitions.key(definition).is_none() { return Err(GameError::UnknownDefinition(definition.clone())); }
                continue;
            }
            if let GameCommand::Interaction(action) = command { action.validate()?; }
            if let GameCommand::ScriptState(state) = command { state.validate()?; }
            if let Some(object) = command.target_object() { self.entity_of(object)?; }
            match command {
                GameCommand::ApplyPeriodicDamage {
                    source: Some(source),
                    ..
                } => {
                    self.entity_of(*source)?;
                }
                GameCommand::DealDamageFrom { target, .. } => {
                    self.entity_of(*target)?;
                }
                GameCommand::SetParent {
                    parent: Some(parent),
                    ..
                } => {
                    self.entity_of(*parent)?;
                }
                _ => {}
            }
        }
        for command in commands {
            // All handles were valid at preflight. A preceding command can
            // despawn the target (including its children). Such deferred work
            // is cancelled, while unknown handles at entry still fail above.
            if command.target_object().is_some_and(|id| !self.contains(id)) { continue; }
            let dependency = match &command {
                GameCommand::ApplyPeriodicDamage { source, .. } => *source,
                GameCommand::DealDamageFrom { target, .. } => Some(*target),
                GameCommand::SetParent { parent, .. } => *parent,
                _ => None,
            };
            if dependency.is_some_and(|id| !self.contains(id)) { continue; }
            let command = match command {
                GameCommand::Scene(scene) => { self.apply_scene_command(scene)?; continue; }
                GameCommand::Spawn { definition, x, y } => { self.spawn(&definition, WorldPosition { x, y })?; continue; }
                GameCommand::Placement(command) => { self.apply_placement_command(command)?; continue; }
                GameCommand::Interaction(command) => { self.apply_interaction_command(command)?; continue; }
                GameCommand::ScriptState(command) => { self.apply_script_state_command(command)?; continue; }
                other => other,
            };
            let command_object = command.object();
            let entity = self.entity_of(command_object)?;
            match command {
                GameCommand::Spawn { .. } | GameCommand::Scene(_) | GameCommand::Placement(_) | GameCommand::Interaction(_) | GameCommand::ScriptState(_) => unreachable!("handled above"),
                GameCommand::ApplyPeriodicDamage {
                    source,
                    key,
                    damage,
                    duration_seconds,
                    interval_seconds,
                    kind,
                    ..
                } => {
                    self.apply_periodic_damage(
                        command_object,
                        source,
                        key,
                        damage,
                        duration_seconds,
                        interval_seconds,
                        kind,
                    )?;
                }
                GameCommand::RemovePeriodicDamage { key, .. } => {
                    self.remove_periodic_damage(command_object, &key)?;
                }
                GameCommand::ConfigureAbilitySpec { key, spec, .. } => self.configure_ability_spec(command_object, key, spec)?,
                GameCommand::SetAbilityEnabled { key, enabled, .. } => { self.set_ability_enabled(command_object, &key, enabled)?; }
                GameCommand::RemoveAbility { key, .. } => { self.remove_ability(command_object, &key)?; }
                GameCommand::DefineEntityResource { key, initial, capacity, .. } => self.define_entity_resource(command_object, &key, initial, capacity)?,
                GameCommand::CreditEntityResource { key, amount, .. } => { self.credit_entity_resource(command_object, &key, amount)?; }
                GameCommand::SetCollisionFilter { filter, .. } => self.set_collision_filter(command_object, filter)?,
                GameCommand::RemoveCollider { .. } => self.remove_collider(command_object)?,
                GameCommand::ConfigureAbility {
                    key,
                    cooldown_seconds,
                    ..
                } => {
                    self.configure_ability(command_object, key, cooldown_seconds)?;
                }
                GameCommand::ActivateAbility { key, .. } => {
                    self.activate_ability(command_object, &key)?;
                }
                GameCommand::EquipArmor { key, durability, .. } => self.equip_armor(command_object, key, durability)?,
                GameCommand::RemoveArmor { .. } => self.remove_armor(command_object)?,
                GameCommand::SetSpriteVisible { name, visible, .. } => self.set_animation_sprite_visible(command_object, &name, visible)?,
                GameCommand::SetFaction { faction, .. } => {
                    self.set_faction(command_object, &faction)?
                }
                GameCommand::SetPath { points, looped, .. } => {
                    self.set_path(command_object, points, looped)?;
                }
                GameCommand::ClearPath { .. } => {
                    self.clear_path(command_object)?;
                }
                GameCommand::SetProjectileSine {
                    amplitude,
                    angular_frequency,
                    phase,
                    ..
                } => {
                    self.set_projectile_sine(command_object, amplitude, angular_frequency, phase)?;
                }
                GameCommand::ClearProjectileTrajectory { .. } => {
                    self.clear_projectile_trajectory(command_object)?;
                }
                GameCommand::SetPosition { x, y, .. } => {
                    self.set_position(command_object, WorldPosition { x, y })?;
                }
                GameCommand::SetDirection { x, y, .. } => {
                    self.set_direction(command_object, x, y)?
                }
                GameCommand::SetCollider {
                    half_width,
                    half_height,
                    sensor,
                    ..
                } => self.set_collider(command_object, half_width, half_height, sensor)?,
                GameCommand::SetParent { parent, .. } => self.set_parent(command_object, parent)?,
                GameCommand::Despawn { .. } => self.despawn(command_object)?,
                GameCommand::DealDamageFrom {
                    target,
                    amount,
                    kind,
                    ..
                } => {
                    self.damage_from(command_object, target, amount, kind.as_deref())?;
                }
                GameCommand::ConfigureWeapon { spec, .. } => {
                    self.configure_weapon(command_object, spec)?;
                }
                GameCommand::RemoveWeapon { .. } => {
                    self.remove_weapon(command_object)?;
                }
                GameCommand::ConfigureTargeting { profile, .. } => {
                    self.configure_targeting(command_object, profile)?;
                }
                GameCommand::RemoveTargeting { .. } => {
                    self.remove_targeting(command_object)?;
                }
                GameCommand::SetLuaTargetPredicate { function_name, .. } => {
                    self.set_lua_target_predicate(command_object, &function_name)?;
                }
                GameCommand::ClearLuaTargetPredicate { .. } => {
                    self.clear_lua_target_predicate(command_object)?;
                }
                GameCommand::FireProjectile {
                    direction_x,
                    direction_y,
                    damage,
                    speed,
                    radius,
                    lifetime,
                    kind,
                    ..
                } => {
                    self.fire_projectile(
                        command_object,
                        (direction_x, direction_y),
                        damage,
                        speed,
                        radius,
                        lifetime,
                        kind,
                    )?;
                }
                GameCommand::SetAnimationState { state, looping, .. } => {
                    self.set_animation_state(command_object, &state, looping)?;
                }
                GameCommand::PlayAnimation { label, looping, .. } => {
                    self.play_animation(command_object, &label, looping)?;
                }
                GameCommand::SetDamage { value, .. } => {
                    self.world.get_mut::<Attack>(entity).expect("attack").damage = value;
                }
                GameCommand::AdjustHealth { delta, .. } => {
                    // Dead entities are never resurrected in place. Explicit revival
                    // is authored by spawning a fresh definition, not by healing corpses.
                    if !delta.is_finite() { return Err(GameError::InvalidCommand("invalid health delta".into())); }
                    let died = {
                        let mut h = self.world.get_mut::<Health>(entity)
                            .ok_or_else(|| GameError::InvalidCommand("target has no health".into()))?;
                        if h.current > 0. { h.current = (h.current + delta).clamp(0., h.max); h.current <= 0. }
                        else { false }
                    };
                    if died { self.on_death(command_object); }
                }
                GameCommand::DealDamage { amount, .. } => self.deal_damage(entity, amount, None, None)?,
                GameCommand::DealTypedDamage { amount, kind, .. } => {
                    self.deal_damage(entity, amount, Some(&kind), None)?
                }
                GameCommand::SetLevel { level, .. } => {
                    {
                        let mut data = self
                            .world
                            .get_mut::<InstanceData>(entity)
                            .expect("instance");
                        let def = Arc::clone(&data.definition);
                        data.formula.set_level(&def, level);
                    }
                    self.refresh_stats(entity)?;
                }
                GameCommand::SetMint { active, .. } => {
                    {
                        let mut data = self
                            .world
                            .get_mut::<InstanceData>(entity)
                            .expect("instance");
                        let def = Arc::clone(&data.definition);
                        data.formula.set_mint(&def, active);
                    }
                    self.refresh_stats(entity)?;
                }
                GameCommand::SetResistance { kind, percent, .. } => {
                    self.world
                        .get_mut::<Resistance>(entity)
                        .expect("resistance")
                        .by_kind
                        .insert(kind, percent);
                }
                GameCommand::ApplySpeedEffect {
                    key,
                    multiplier,
                    seconds,
                    ..
                } => {
                    let mut effects = self.world.get_mut::<SpeedEffects>(entity).expect("effects");
                    effects.active.retain(|e| e.key != key);
                    if seconds > 0.0 {
                        effects.active.push(SpeedEffect {
                            key,
                            multiplier,
                            remaining_seconds: seconds,
                        });
                    }
                }
                GameCommand::RemoveSpeedEffect { key, .. } => self
                    .world
                    .get_mut::<SpeedEffects>(entity)
                    .expect("effects")
                    .active
                    .retain(|e| e.key != key),
            }
        }
        Ok(())
    }
    /// All sources of damage share resistance, armor, health and events.
    fn deal_damage(&mut self, entity: Entity, amount: f32, kind: Option<&str>,
        source: Option<ObjectId>) -> Result<(), GameError> {
        if !amount.is_finite() || amount < 0. {
            return Err(GameError::InvalidCommand("invalid damage".into()));
        }
        let resistance = kind.and_then(|name| self.world.get::<Resistance>(entity)
            .and_then(|r| r.by_kind.get(name))).copied().unwrap_or(0.);
        let damage = (f64::from(amount) * (1. - f64::from(resistance) / 100.)).max(0.);
        if !damage.is_finite() || damage > f32::MAX as f64 {
            return Err(GameError::InvalidCommand("damage overflows f32".into()));
        }
        let was_alive = self.world.get::<Health>(entity)
            .ok_or_else(|| GameError::InvalidCommand("target has no health".into()))?.current > 0.;
        if !was_alive { return Ok(()); }
        let mut body_damage = damage as f32;
        let mut armor_event = None;
        if let Some(mut armor) = self.world.get_mut::<Armor>(entity) {
            let absorbed = armor.absorb(body_damage);
            body_damage -= absorbed;
            if absorbed > 0. {
                armor_event = Some((armor.key.clone(), absorbed, armor.current, armor.max));
            }
        }
        let mut health = self.world.get_mut::<Health>(entity).expect("validated health");
        health.current = (health.current - body_damage).max(0.);
        let now_dead = health.current <= 0.;
        drop(health);
        if let Some(id) = self.world.get::<Identity>(entity).map(|v| v.public_id) {
            // Keep Damage first for existing consumers (including periodic effects).
            self.events.push(GameEvent::Damage { source, target: id, amount: body_damage });
            if let Some((key, amount, remaining, max)) = armor_event {
                self.events.push(GameEvent::ArmorDamaged { source, target: id, key: key.clone(), amount, remaining, max });
                if remaining == 0. { self.events.push(GameEvent::ArmorBroken { source, target: id, key }); }
            }
            if now_dead { self.on_death(id); }
        }
        Ok(())
    }
    fn refresh_stats(&mut self, entity: Entity) -> Result<(), GameError> {
        let (hp, damage, speed) = {
            let mut data = self
                .world
                .get_mut::<InstanceData>(entity)
                .expect("instance");
            let def = Arc::clone(&data.definition);
            (
                sample_initial(&mut data.formula, &def, "hp", def.stats.hp)?,
                sample_initial(&mut data.formula, &def, "damage", def.stats.damage)?,
                sample_initial(&mut data.formula, &def, "speed", def.stats.speed)?,
            )
        };
        let died = {
            let mut h = self.world.get_mut::<Health>(entity).expect("health");
            let alive = h.current > 0.;
            // Preserve missing HP. Stat recalculation is not resurrection.
            let missing = (h.max - h.current).max(0.0);
            h.max = hp;
            h.current = if alive { (hp - missing).max(0.0) } else { 0. };
            alive && h.current <= 0.
        };
        if died {
            let id = self.world.get::<Identity>(entity).expect("identity").public_id;
            self.on_death(id);
        }
        self.world.get_mut::<Attack>(entity).expect("attack").damage = damage;
        self.world
            .get_mut::<Velocity>(entity)
            .expect("velocity")
            .units_per_second = speed;
        Ok(())
    }
    /// Attach a prepared animation to an existing entity (script API uses public handles).
    pub fn attach_animation(
        &mut self,
        id: ObjectId,
        asset: Arc<AnimationAsset>,
    ) -> Result<(), GameError> {
        let entity = *self
            .entities
            .get(&id)
            .ok_or(GameError::UnknownEntity(id.0))?;
        let player = AnimationComponent(AnimationPlayer::new(asset));
        self.world
            .entity_mut(entity)
            .insert((player, AnimationDrawList::default()));
        Ok(())
    }
    pub fn play_animation(
        &mut self,
        id: ObjectId,
        label: &str,
        looping: bool,
    ) -> Result<(), GameError> {
        let entity = *self
            .entities
            .get(&id)
            .ok_or(GameError::UnknownEntity(id.0))?;
        let mut player = self
            .world
            .get_mut::<AnimationComponent>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity has no animation".into()))?;
        player.0.play(label, looping).map_err(GameError::InvalidCommand)?;
        let draw = player.0.render_sprites().map_err(GameError::InvalidContent)?;
        self.world.get_mut::<AnimationDrawList>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity has no PAM draw list".into()))?.0 = draw;
        Ok(())
    }
    /// Start playback of the complete PAM main timeline, including unlabeled assets.
    pub fn play_animation_all(&mut self, id: ObjectId, looping: bool) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        let mut player = self.world.get_mut::<AnimationComponent>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity has no animation".into()))?;
        player.0.play_all(looping);
        Ok(())
    }

    /// Select alternative PAM layers by their original nested-sprite names.
    /// The shared asset is immutable; each object controls its own visibility.
    pub fn set_animation_hidden_sprites(
        &mut self, id: ObjectId, names: &[String],
    ) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        let draw = {
            let mut animation = self.world.get_mut::<AnimationComponent>(entity)
                .ok_or_else(|| GameError::InvalidCommand("entity has no PAM animation".into()))?;
            animation.0.set_hidden_sprites(names).map_err(GameError::InvalidContent)?;
            animation.0.render_sprites().map_err(GameError::InvalidContent)?
        };
        self.world.get_mut::<AnimationDrawList>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity has no PAM draw list".into()))?.0 = draw;
        Ok(())
    }

    pub fn set_animation_sprite_visible(
        &mut self, id: ObjectId, name: &str, visible: bool,
    ) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        let draw = {
            let mut animation = self.world.get_mut::<AnimationComponent>(entity)
                .ok_or_else(|| GameError::InvalidCommand("entity has no PAM animation".into()))?;
            animation.0.set_sprite_visible(name, visible).map_err(GameError::InvalidContent)?;
            animation.0.render_sprites().map_err(GameError::InvalidContent)?
        };
        self.world.get_mut::<AnimationDrawList>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity has no PAM draw list".into()))?.0 = draw;
        Ok(())
    }

    pub fn set_animation_sprite_visibility(&mut self, id: ObjectId, changes: &[(&str, bool)]) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        let draw = {
            let mut animation = self.world.get_mut::<AnimationComponent>(entity)
                .ok_or_else(|| GameError::InvalidCommand("entity has no PAM animation".into()))?;
            animation.0.set_sprite_visibility(changes).map_err(GameError::InvalidContent)?;
            animation.0.render_sprites().map_err(GameError::InvalidContent)?
        };
        self.world.get_mut::<AnimationDrawList>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity has no PAM draw list".into()))?.0 = draw;
        Ok(())
    }

    /// Pause/resume without restarting the clip or discarding its frame.
    pub fn pause_animation(&mut self, id: ObjectId, paused: bool) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        let mut player = self
            .world
            .get_mut::<AnimationComponent>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity has no animation".into()))?;
        player.0.set_paused(paused);
        Ok(())
    }

    /// Set playback speed independently from the fixed game simulation rate.
    pub fn set_animation_speed(&mut self, id: ObjectId, speed: f32) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        let mut player = self
            .world
            .get_mut::<AnimationComponent>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity has no animation".into()))?;
        player.0.set_speed(speed).map_err(GameError::InvalidCommand)
    }

    /// (frame, playing, paused, speed) for diagnostics and clip transitions.
    pub fn animation_state(&self, id: ObjectId) -> Option<(usize, bool, bool, f32)> {
        let entity = *self.entities.get(&id)?;
        let player = self.world.get::<AnimationComponent>(entity)?;
        Some((
            player.0.frame,
            player.0.playing,
            player.0.paused,
            player.0.speed,
        ))
    }

    /// Attach an author-provided mapping of logical states to PAM clip labels.
    /// Existing animation bindings remain valid and are not automatically replaced.
    pub fn attach_animation_controller(
        &mut self,
        id: ObjectId,
        bindings: &[(String, String)],
    ) -> Result<(), GameError> {
        self.attach_animation_controller_with_terminal(id, bindings, &[])
    }

    /// Terminal animation states (such as death) hold their final frame instead
    /// of falling back to idle after the clip ends. No gameplay logic is implied.
    pub fn attach_animation_controller_with_terminal(
        &mut self, id: ObjectId, bindings: &[(String, String)], terminal: &[String],
    ) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        let player = self.world.get::<AnimationComponent>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity has no PAM animation".into()))?;
        let controller = AnimationStateController::new_with_terminal(&player.0.asset, bindings, terminal)
            .map_err(GameError::InvalidContent)?;
        self.play_animation(id, controller.clip("idle").expect("validated idle"), true)?;
        self.animation_controllers.insert(id, controller);
        Ok(())
    }

    /// Optional per-state rates from the animation catalog. Old profiles keep manual speed control.
    pub(crate) fn configure_animation_state_speeds(&mut self, id: ObjectId,
        speeds: HashMap<String, f32>) -> Result<(), GameError> {
        let controller = self.animation_controllers.get_mut(&id)
            .ok_or_else(|| GameError::InvalidCommand("entity has no animation controller".into()))?;
        controller.set_state_speeds(speeds).map_err(GameError::InvalidContent)?;
        let speed = controller.state_speed(&controller.state);
        if let Some(speed) = speed { self.set_animation_speed(id, speed)?; }
        Ok(())
    }

    /// Play a logical state once or looping. One-shot clips resume idle/walk on completion.
    /// Explicit looping action states stay active until changed to idle/walk or another state.
    /// States are only labels: gameplay decides when an attack or death happens.
    pub fn set_animation_state(
        &mut self, id: ObjectId, state: &str, looping: bool,
    ) -> Result<(), GameError> {
        let clip = self.animation_controllers.get(&id)
            .ok_or_else(|| GameError::InvalidCommand("entity has no animation controller".into()))?
            .clip(state)
            .ok_or_else(|| GameError::InvalidCommand(format!("unknown animation state '{state}'")))?
            .to_owned();
        self.play_animation(id, &clip, looping)?;
        let controller = self.animation_controllers.get_mut(&id).expect("validated controller");
        controller.state = state.to_owned();
        controller.one_shot = !looping;
        let speed = controller.state_speed(state);
        if let Some(speed) = speed { self.set_animation_speed(id, speed)?; }
        Ok(())
    }

    pub fn logical_animation_state(&self, id: ObjectId) -> Option<&str> {
        self.animation_controllers.get(&id).map(|c| c.state.as_str())
    }

    fn update_animation_controllers(&mut self, moved: &std::collections::HashSet<ObjectId>)
        -> Result<(), GameError> {
        let mut changes = Vec::new();
        // Deterministic order; an animation controller never changes game simulation movement.
        let mut ids: Vec<_> = self.animation_controllers.keys().copied().collect();
        ids.sort_by_key(|id| id.0);
        for id in ids {
            let Some(controller) = self.animation_controllers.get(&id) else { continue; };
            let moving = moved.contains(&id);
            // An exhausted terminal clip must not resurrect the idle animation.
            if controller.is_terminal() { continue; }
            // Explicit looping actions (e.g. eat) own playback until gameplay
            // switches back to idle/walk. Movement must not cancel them each tick.
            if !controller.one_shot && controller.state != "idle" && controller.state != "walk" {
                continue;
            }
            if controller.one_shot {
                let playing = self.animation_state(id).is_some_and(|(_, playing, _, _)| playing);
                if playing { continue; }
            }
            let desired = controller.resolve_motion(moving);
            if desired != controller.state || controller.one_shot {
                changes.push((id, desired.to_owned()));
            }
        }
        for (id, state) in changes {
            // Use the same transition path as explicit Lua state changes.
            self.set_animation_state(id, &state, true)?;
        }
        Ok(())
    }

    pub fn drain_animation_events(&mut self) -> Vec<AnimationDomainEvent> {
        std::mem::take(&mut self.animation_events)
    }
    /// Consume only events owned by this adapter, leaving other objects' events
    /// available to Lua and other host systems.
    #[cfg(feature = "td-toolkit")]
    pub(crate) fn take_animation_events_for(&mut self, mut owns: impl FnMut(ObjectId) -> bool)
        -> Vec<AnimationDomainEvent> {
        let mut selected = Vec::new();
        let mut remaining = Vec::new();
        for event in self.drain_animation_events() {
            if owns(event.object) { selected.push(event); } else { remaining.push(event); }
        }
        self.animation_events = remaining;
        selected
    }
    pub fn draw_sprites(&self, id: ObjectId) -> Option<&[crate::animation::DrawSprite]> {
        let entity = *self.entities.get(&id)?;
        Some(&self.world.get::<AnimationDrawList>(entity)?.0)
    }
    pub fn sample_formula(&mut self, id: ObjectId, name: &str) -> Result<f64, GameError> {
        let entity = *self
            .entities
            .get(&id)
            .ok_or(GameError::UnknownEntity(id.0))?;
        let mut data = self
            .world
            .get_mut::<InstanceData>(entity)
            .expect("instance");
        let def = Arc::clone(&data.definition);
        data.formula.sample(&def, name)
    }
    pub fn health(&self, id: ObjectId) -> Option<f32> {
        self.world
            .get::<Health>(*self.entities.get(&id)?)
            .map(|h| h.current)
    }
    pub fn max_health(&self, id: ObjectId) -> Option<f32> {
        self.world.get::<Health>(*self.entities.get(&id)?).map(|h| h.max)
    }
    pub fn armor(&self, id: ObjectId) -> Option<&Armor> {
        self.world.get::<Armor>(*self.entities.get(&id)?)
    }
    pub fn equip_armor(&mut self, id: ObjectId, key: String, durability: f32) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        if self.health(id).is_none_or(|h| h <= 0.) {
            return Err(GameError::InvalidCommand("armor requires a living actor".into()));
        }
        self.world.entity_mut(entity).insert(Armor::new(key, durability)?);
        Ok(())
    }
    pub fn remove_armor(&mut self, id: ObjectId) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        self.world.entity_mut(entity).remove::<Armor>();
        Ok(())
    }
    pub fn attack_damage(&self, id: ObjectId) -> Option<f32> {
        self.world
            .get::<Attack>(*self.entities.get(&id)?)
            .map(|a| a.damage)
    }
    pub fn position(&self, id: ObjectId) -> Option<WorldPosition> {
        self.world
            .get::<WorldPosition>(*self.entities.get(&id)?)
            .copied()
    }
    /// Current fixed simulation tick (does not depend on render frames).
    /// Advance the simulation by wall-clock time without coupling it to render FPS.
    /// `max_steps` bounds catch-up work; remaining time is retained for the next call.
    pub fn advance_seconds(&mut self, elapsed: f64, max_steps: u32) -> Result<u32, GameError> {
        if !elapsed.is_finite() || elapsed < 0.0 || !(self.accumulated_seconds + elapsed).is_finite() {
            return Err(GameError::InvalidCommand(
                "elapsed time must be finite and >= 0".into(),
            ));
        }
        if max_steps == 0 || self.scene.status() != SceneStatus::Running {
            return Ok(0);
        }
        self.accumulated_seconds += elapsed;
        let dt = match self.tick {
            GameTick::Hz30 => 1.0 / 30.0,
            GameTick::Hz60 => 1.0 / 60.0,
        };
        let mut count = 0;
        while self.accumulated_seconds + 1e-10 >= dt && count < max_steps && self.scene.status() == SceneStatus::Running {
            self.step()?;
            self.accumulated_seconds = (self.accumulated_seconds - dt).max(0.);
            count += 1;
        }
        Ok(count)
    }
    /// Fixed-step wall-clock adapter for games with Lua-driven target filters.
    pub fn advance_seconds_with_lua(
        &mut self,
        elapsed: f64,
        max_steps: u32,
        lua: &crate::scripting::LuaRuntime,
    ) -> Result<u32, GameError> {
        if !elapsed.is_finite() || elapsed < 0.0 || !(self.accumulated_seconds + elapsed).is_finite() {
            return Err(GameError::InvalidCommand(
                "elapsed time must be finite and >= 0".into(),
            ));
        }
        if max_steps == 0 || self.scene.status() != SceneStatus::Running {
            return Ok(0);
        }
        self.accumulated_seconds += elapsed;
        let dt = match self.tick {
            GameTick::Hz30 => 1.0 / 30.0,
            GameTick::Hz60 => 1.0 / 60.0,
        };
        let mut count = 0;
        while self.accumulated_seconds + 1e-10 >= dt && count < max_steps && self.scene.status() == SceneStatus::Running {
            self.step_with_lua(lua)?;
            self.accumulated_seconds = (self.accumulated_seconds - dt).max(0.);
            count += 1;
        }
        Ok(count)
    }

    pub fn interpolation_alpha(&self) -> f64 {
        let dt = match self.tick {
            GameTick::Hz30 => 1.0 / 30.0,
            GameTick::Hz60 => 1.0 / 60.0,
        };
        (self.accumulated_seconds / dt).clamp(0.0, 1.0)
    }
    pub fn tick_index(&self) -> u64 {
        self.tick_index
    }
    pub fn tick_duration(&self) -> f32 {
        self.tick.seconds()
    }
    pub fn drain_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }
    pub fn contains(&self, id: ObjectId) -> bool {
        self.entities.contains_key(&id)
    }

    pub fn faction(&self, id: ObjectId) -> Option<&str> {
        let entity = *self.entities.get(&id)?;
        self.world.get::<Faction>(entity).map(|f| f.0.as_str())
    }
    pub fn set_faction(&mut self, id: ObjectId, faction: &str) -> Result<(), GameError> {
        if faction.is_empty() || faction.len() > 128 {
            return Err(GameError::InvalidCommand("invalid faction ID".into()));
        }
        let entity = self.entity_of(id)?;
        self.world
            .entity_mut(entity)
            .insert(Faction(faction.to_owned()));
        Ok(())
    }
    pub fn set_faction_relation(&mut self, attacker: &str, victim: &str, allowed: bool) {
        self.relations.set(attacker, victim, allowed);
    }
    /// Assign a logical lane to an actor (or clear it for free-form combat).
    pub fn set_combat_lane(&mut self, id: ObjectId, lane: Option<i32>) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        if let Some(lane) = lane {
            self.world.entity_mut(entity).insert(CombatLane(lane));
        } else {
            self.world.entity_mut(entity).remove::<CombatLane>();
        }
        Ok(())
    }

    pub fn combat_lane(&self, id: ObjectId) -> Option<i32> {
        let entity = *self.entities.get(&id)?;
        self.world.get::<CombatLane>(entity).map(|lane| lane.0)
    }

    pub fn can_damage(&self, attacker: ObjectId, victim: ObjectId) -> Result<bool, GameError> {
        let a = self
            .faction(attacker)
            .ok_or(GameError::UnknownEntity(attacker.0))?;
        let b = self
            .faction(victim)
            .ok_or(GameError::UnknownEntity(victim.0))?;
        Ok(self.relations.can_damage(a, b))
    }
    /// Directed friendly-fire filtering is only used for attacks with an explicit source.
    /// Existing `deal_damage` commands remain environmental / source-free damage.
    pub fn damage_from(
        &mut self,
        source: ObjectId,
        target: ObjectId,
        amount: f32,
        kind: Option<&str>,
    ) -> Result<bool, GameError> {
        if !amount.is_finite() || amount < 0.0 {
            return Err(GameError::InvalidCommand(
                "damage must be finite and nonnegative".into(),
            ));
        }
        self.entity_of(source)?;
        let entity = self.entity_of(target)?;
        if !self.can_damage(source, target)? {
            return Ok(false);
        }
        self.deal_damage(entity, amount, kind, Some(source))?;
        Ok(true)
    }
    /// Assign a local-coordinate waypoint route. The object's existing speed,
    /// status multipliers and fixed simulation tick determine travel distance.
    pub fn set_path(
        &mut self,
        id: ObjectId,
        points: Vec<Waypoint>,
        looped: bool,
    ) -> Result<(), GameError> {
        self.entity_of(id)?;
        let path = WaypointPath::new(points, looped)?;
        self.paths.insert(id, path);
        Ok(())
    }

    pub fn clear_path(&mut self, id: ObjectId) -> Result<(), GameError> {
        self.entity_of(id)?;
        self.paths.remove(&id);
        Ok(())
    }

    pub fn path_state(&self, id: ObjectId) -> Option<(usize, bool)> {
        self.paths.get(&id).map(|path| (path.next, path.finished))
    }

    /// Configure a curved projectile after spawning it with `fire_projectile`.
    /// Unconfigured projectiles retain their original straight trajectories.
    pub fn set_projectile_sine(
        &mut self,
        id: ObjectId,
        amplitude: f32,
        angular_frequency: f32,
        phase: f32,
    ) -> Result<(), GameError> {
        let trajectory = SineTrajectory::new(amplitude, angular_frequency, phase)?;
        let entity = self.entity_of(id)?;
        if self.world.get::<Projectile>(entity).is_none() {
            return Err(GameError::InvalidCommand(
                "trajectory target is not a projectile".into(),
            ));
        }
        self.world.entity_mut(entity).insert(trajectory);
        Ok(())
    }

    pub fn clear_projectile_trajectory(&mut self, id: ObjectId) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        if self.world.get::<Projectile>(entity).is_none() {
            return Err(GameError::InvalidCommand(
                "trajectory target is not a projectile".into(),
            ));
        }
        self.world.entity_mut(entity).remove::<SineTrajectory>();
        Ok(())
    }

    pub fn set_direction(&mut self, id: ObjectId, x: f32, y: f32) -> Result<(), GameError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(GameError::InvalidCommand("direction must be finite".into()));
        }
        let entity = self.entity_of(id)?;
        self.world.entity_mut(entity).insert(MoveDirection { x, y });
        Ok(())
    }
    pub fn set_acceleration(&mut self, id: ObjectId, x: f32, y: f32) -> Result<(), GameError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(GameError::InvalidCommand(
                "acceleration must be finite".into(),
            ));
        }
        let entity = self.entity_of(id)?;
        self.world.entity_mut(entity).insert(Acceleration { x, y });
        Ok(())
    }
    pub fn set_collider(
        &mut self,
        id: ObjectId,
        half_width: f32,
        half_height: f32,
        sensor: bool,
    ) -> Result<(), GameError> {
        let collider = Collider {
            half_width,
            half_height,
            sensor,
        };
        if !collider.valid() {
            return Err(GameError::InvalidCommand(
                "invalid collider dimensions".into(),
            ));
        }
        let entity = self.entity_of(id)?;
        self.world.entity_mut(entity).insert(collider);
        Ok(())
    }
    /// Filter only contact/trigger detection; projectile targeting is independent.
    pub fn set_collision_filter(&mut self, id: ObjectId, filter: CollisionFilter) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        self.world.entity_mut(entity).insert(filter);
        Ok(())
    }
    pub fn remove_collider(&mut self, id: ObjectId) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        self.world.entity_mut(entity).remove::<Collider>();
        self.world.entity_mut(entity).remove::<ColliderOffset>();
        self.contacts.remove(id, &mut self.events);
        Ok(())
    }
    pub fn collision_contacts(&self, id: ObjectId) -> Vec<ObjectId> { self.contacts.contacts(id) }
    pub fn trigger_occupants(&self, id: ObjectId) -> Vec<ObjectId> { self.contacts.occupants(id) }

    /// Offset an existing AABB from its entity origin, in world-axis units.
    /// Useful for graphics whose PAM coordinates are not centered on the actor.
    pub fn set_collider_offset(&mut self, id: ObjectId, x: f32, y: f32) -> Result<(), GameError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(GameError::InvalidCommand("collider offset must be finite".into()));
        }
        let entity = self.entity_of(id)?;
        if self.world.get::<Collider>(entity).is_none() {
            return Err(GameError::InvalidCommand("entity has no collider".into()));
        }
        self.world.entity_mut(entity).insert(ColliderOffset { x, y });
        Ok(())
    }
    fn collider_center(&self, entity: Entity, position: WorldPosition) -> (f32, f32) {
        let offset = self.world.get::<ColliderOffset>(entity).copied().unwrap_or_default();
        (position.x + offset.x, position.y + offset.y)
    }

    /// Move a free root actor while preserving the rest of its transform.
    /// Grid-owned actors must use shift_placed_object instead.
    pub fn set_position(&mut self, id: ObjectId, position: WorldPosition) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        if self.parent(id).is_some() || self.placement_grid().is_some_and(|g| g.iter().any(|p| p.object == id)) {
            return Err(GameError::InvalidCommand("position requires an unplaced root actor".into()));
        }
        let mut local = *self.world.get::<LocalTransform>(entity).expect("local transform");
        local.x = position.x; local.y = position.y;
        self.set_transform(id, local)?;
        if self.combat_lane(id).is_some() {
            let row = self.placement_grid().and_then(|g| g.layout().cell_at(position.x, position.y)).map(|p| p.row);
            if let Some(row) = row { self.set_combat_lane(id, Some(row))?; }
        }
        Ok(())
    }
    pub fn set_transform(&mut self, id: ObjectId, local: LocalTransform) -> Result<(), GameError> {
        if ![
            local.x,
            local.y,
            local.rotation,
            local.scale_x,
            local.scale_y,
        ]
        .iter()
        .all(|v| v.is_finite())
        {
            return Err(GameError::InvalidCommand("transform must be finite".into()));
        }
        let entity = self.entity_of(id)?;
        self.world.entity_mut(entity).insert(local);
        self.sync_transforms()?;
        Ok(())
    }
    pub fn world_transform(&self, id: ObjectId) -> Option<LocalTransform> {
        let entity = *self.entities.get(&id)?;
        self.world.get::<WorldPosition>(entity).map(|p| {
            // Full inherited affine transform computed without exposing the ECS world.
            let mut chain = Vec::new();
            let mut current = id;
            while let Some(&e) = self.entities.get(&current) {
                chain.push(*self.world.get::<LocalTransform>(e).unwrap());
                if let Some(parent) = self.world.get::<ParentId>(e) {
                    current = parent.0;
                } else {
                    break;
                }
            }
            let mut iter = chain.into_iter().rev();
            let mut composed = iter.next().unwrap_or(LocalTransform::translation(p.x, p.y));
            for child in iter {
                composed = composed.compose(child);
            }
            composed
        })
    }
    pub fn parent(&self, id: ObjectId) -> Option<ObjectId> {
        self.entities
            .get(&id)
            .and_then(|e| self.world.get::<ParentId>(*e))
            .map(|p| p.0)
    }
    pub fn children(&self, id: ObjectId) -> Vec<ObjectId> {
        let mut items: Vec<_> = self
            .entities
            .keys()
            .copied()
            .filter(|child| self.parent(*child) == Some(id))
            .collect();
        items.sort_by_key(|id| id.0);
        items
    }
    /// Attach without moving the child in local space. Cycles are forbidden.
    pub fn set_parent(
        &mut self,
        child: ObjectId,
        parent: Option<ObjectId>,
    ) -> Result<(), GameError> {
        let entity = self.entity_of(child)?;
        if let Some(parent_id) = parent {
            self.entity_of(parent_id)?;
            let mut ancestor = Some(parent_id);
            while let Some(id) = ancestor {
                if id == child {
                    return Err(GameError::InvalidCommand("parent cycle".into()));
                }
                ancestor = self.parent(id);
            }
            self.world.entity_mut(entity).insert(ParentId(parent_id));
        } else {
            self.world.entity_mut(entity).remove::<ParentId>();
        }
        self.sync_transforms()?;
        self.events.push(GameEvent::ParentChanged { child, parent });
        Ok(())
    }
    pub fn set_child_policy(
        &mut self,
        id: ObjectId,
        policy: OnParentRemoved,
    ) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        self.world.entity_mut(entity).insert(policy);
        Ok(())
    }
    pub fn spawn_child(
        &mut self,
        definition_id: &str,
        parent: ObjectId,
        local: LocalTransform,
    ) -> Result<ObjectId, GameError> {
        self.entity_of(parent)?;
        let id = self.spawn(
            definition_id,
            WorldPosition {
                x: local.x,
                y: local.y,
            },
        )?;
        self.set_transform(id, local)?;
        self.set_parent(id, Some(parent))?;
        Ok(id)
    }
    /// Despawns children recursively or detaches them according to the parent's policy.
    pub fn despawn(&mut self, id: ObjectId) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        let policy = self
            .world
            .get::<OnParentRemoved>(entity)
            .copied()
            .unwrap_or_default();
        for child in self.children(id) {
            match policy {
                OnParentRemoved::Despawn => self.despawn(child)?,
                OnParentRemoved::Detach => {
                    let transform = self.world_transform(child).expect("valid hierarchy");
                    self.set_parent(child, None)?;
                    self.set_transform(child, transform)?;
                }
            }
        }
        self.remove_entity_state(id, entity);
        Ok(())
    }
    /// Legacy radius query. The new targeting pipeline does not change this API.
    pub fn targets_in_range(
        &self,
        source: ObjectId,
        radius: f32,
    ) -> Result<Vec<ObjectId>, GameError> {
        self.query_targets(source, &TargetingProfile::circle(radius))
    }

    /// Configure the default automatic-weapon targeting profile of this entity.
    /// This profile overrides the weapon's legacy `range` targeting *shape*;
    /// weapon timing and projectile behavior remain the same.
    pub fn configure_targeting(
        &mut self,
        id: ObjectId,
        profile: TargetingProfile,
    ) -> Result<(), GameError> {
        profile.validate()?;
        let entity = self.entity_of(id)?;
        self.world.entity_mut(entity).insert(profile);
        Ok(())
    }

    pub fn remove_targeting(&mut self, id: ObjectId) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        self.world.entity_mut(entity).remove::<TargetingProfile>();
        Ok(())
    }

    pub fn targeting_profile(&self, id: ObjectId) -> Option<&TargetingProfile> {
        self.world.get::<TargetingProfile>(*self.entities.get(&id)?)
    }

    /// Register a pure Rust predicate for *automatic* weapon targeting.
    /// Callbacks run on read-only candidate snapshots. Removing the entity
    /// discards the callback; an explicit clear restores the built-in policy.
    pub fn set_target_predicate<F>(
        &mut self,
        source: ObjectId,
        predicate: F,
    ) -> Result<(), GameError>
    where
        F: Fn(&TargetCandidate) -> bool + Send + Sync + 'static,
    {
        self.entity_of(source)?;
        self.target_predicates.insert(source, Arc::new(predicate));
        Ok(())
    }

    pub fn clear_target_predicate(&mut self, source: ObjectId) -> Result<(), GameError> {
        self.entity_of(source)?;
        self.target_predicates.remove(&source);
        Ok(())
    }

    /// Names a Lua global function to apply after the built-in targeting filters.
    /// `step()` rejects an armed Lua weapon; use `step_with_lua(&runtime)`.
    pub fn set_lua_target_predicate(
        &mut self,
        source: ObjectId,
        function_name: &str,
    ) -> Result<(), GameError> {
        self.entity_of(source)?;
        if function_name.is_empty()
            || function_name.len() > 128
            || !function_name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || function_name.as_bytes()[0].is_ascii_digit()
        {
            return Err(GameError::InvalidCommand(
                "invalid Lua predicate identifier".into(),
            ));
        }
        self.lua_target_predicates
            .insert(source, function_name.to_owned());
        Ok(())
    }

    pub fn clear_lua_target_predicate(&mut self, source: ObjectId) -> Result<(), GameError> {
        self.entity_of(source)?;
        self.lua_target_predicates.remove(&source);
        Ok(())
    }

    /// Pipeline: geometry -> faction/health filters -> optional custom predicate
    /// -> deterministic ranking. User code executes outside ECS mutation.
    pub fn query_target_candidates_with<F>(
        &self,
        source: ObjectId,
        profile: &TargetingProfile,
        custom_filter: F,
    ) -> Result<Vec<TargetCandidate>, GameError>
    where
        F: FnMut(&TargetCandidate) -> bool,
    {
        let mut ids: Vec<_> = self.entities.keys().copied().collect();
        ids.sort_unstable_by_key(|id| id.0);
        self.query_target_candidates_from_ids(source, profile, ids, custom_filter)
    }

    // The automatic combat phase can supply a pruned list in public ID order.
    // Health, faction and geometry are still evaluated against the live world.
    fn query_target_candidates_from_ids<F>(
        &self, source: ObjectId, profile: &TargetingProfile,
        ids: impl IntoIterator<Item = ObjectId>, mut custom_filter: F,
    ) -> Result<Vec<TargetCandidate>, GameError>
    where F: FnMut(&TargetCandidate) -> bool,
    {
        profile.validate()?;
        let origin = self
            .position(source)
            .ok_or(GameError::UnknownEntity(source.0))?;
        let mut result = Vec::new();
        for id in ids {
            if id == source || self.is_projectile(id) {
                continue;
            }
            let Some(health) = self.health(id) else {
                continue;
            };
            if health <= 0.0 {
                continue;
            }
            if profile.require_hostile && !self.can_damage(source, id)? {
                continue;
            }
            if profile
                .faction
                .as_deref()
                .is_some_and(|f| self.faction(id) != Some(f))
            {
                continue;
            }
            if profile.min_health.is_some_and(|min| health < min)
                || profile.max_health.is_some_and(|max| health > max)
            {
                continue;
            }
            let p = self.position(id).expect("actor position");
            if !profile.detection.contains((origin.x, origin.y), (p.x, p.y)) {
                continue;
            }
            let candidate = TargetCandidate {
                id,
                position: (p.x, p.y),
                health,
                distance_squared: distance_squared((origin.x, origin.y), (p.x, p.y)),
                forward: forward_projection(profile.detection, (origin.x, origin.y), (p.x, p.y)),
            };
            if custom_filter(&candidate) {
                result.push(candidate);
            }
        }
        sort_candidates(&mut result, profile.selection);
        Ok(result)
    }

    pub fn query_targets(
        &self,
        source: ObjectId,
        profile: &TargetingProfile,
    ) -> Result<Vec<ObjectId>, GameError> {
        self.query_targets_with(source, profile, |_| true)
    }

    /// Custom rules may be implemented in Rust or via a Lua predicate adapter.
    pub fn query_targets_with<F>(
        &self,
        source: ObjectId,
        profile: &TargetingProfile,
        filter: F,
    ) -> Result<Vec<ObjectId>, GameError>
    where
        F: FnMut(&TargetCandidate) -> bool,
    {
        Ok(self
            .query_target_candidates_with(source, profile, filter)?
            .into_iter()
            .map(|c| c.id)
            .collect())
    }

    /// User-defined ordering can override the builtin selection stage.
    /// The input is prefiltered and ranked deterministically before this comparator.
    pub fn query_targets_sorted_by<F>(
        &self,
        source: ObjectId,
        profile: &TargetingProfile,
        mut compare: F,
    ) -> Result<Vec<ObjectId>, GameError>
    where
        F: FnMut(&TargetCandidate, &TargetCandidate) -> std::cmp::Ordering,
    {
        let mut candidates = self.query_target_candidates_with(source, profile, |_| true)?;
        candidates.sort_by(|a, b| compare(a, b).then_with(|| a.id.0.cmp(&b.id.0)));
        Ok(candidates.into_iter().map(|c| c.id).collect())
    }
    /// Equip any health-bearing entity with an automated weapon. An immediate
    /// attack is selected by setting projectile_speed to zero.
    pub fn configure_weapon(&mut self, id: ObjectId, spec: WeaponSpec) -> Result<(), GameError> {
        spec.validate()?;
        let entity = self.entity_of(id)?;
        if self.world.get::<Health>(entity).is_none() {
            return Err(GameError::InvalidCommand(
                "weapon requires a living actor".into(),
            ));
        }
        if self.world.get::<AttackDriver>(entity).is_some() {
            return Err(GameError::InvalidCommand("actor uses animation-driven attacks".into()));
        }
        self.world.entity_mut(entity).insert(Weapon {
            spec,
            remaining_seconds: 0.0,
        });
        Ok(())
    }

    /// Legacy free ability API; effect execution remains event-driven.
    pub fn configure_ability(&mut self, id: ObjectId, key: String, cooldown_seconds: f32) -> Result<(), GameError> {
        self.configure_ability_spec(id, key, AbilitySpec { cooldown_seconds, costs: Vec::new() })
    }
    pub fn configure_ability_spec(&mut self, id: ObjectId, key: String, spec: AbilitySpec) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        self.world.get_mut::<AbilitySlots>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity does not support abilities".into()))?
            .configure(key, spec, self.tick)
    }
    pub fn set_ability_enabled(&mut self, id: ObjectId, key: &str, enabled: bool) -> Result<bool, GameError> {
        let entity = self.entity_of(id)?;
        Ok(self.world.get_mut::<AbilitySlots>(entity).is_some_and(|mut slots| slots.set_enabled(key, enabled)))
    }
    pub fn remove_ability(&mut self, id: ObjectId, key: &str) -> Result<bool, GameError> {
        let entity = self.entity_of(id)?;
        Ok(self.world.get_mut::<AbilitySlots>(entity).is_some_and(|mut slots| slots.remove(key)))
    }
    pub fn entity_resources(&self, id: ObjectId) -> Result<&ResourceBank, GameError> {
        self.world.get::<ResourceBank>(self.entity_of(id)?)
            .ok_or_else(|| GameError::InvalidCommand("entity has no resource bank".into()))
    }
    pub fn define_entity_resource(&mut self, id: ObjectId, key: &str, initial: u64, capacity: u64) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        self.world.get_mut::<ResourceBank>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity has no resource bank".into()))?.define(key, initial, capacity)
    }
    pub fn credit_entity_resource(&mut self, id: ObjectId, key: &str, amount: u64) -> Result<u64, GameError> {
        let entity = self.entity_of(id)?;
        self.world.get_mut::<ResourceBank>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity has no resource bank".into()))?.credit(key, amount)
    }
    pub fn ability_readiness(&self, id: ObjectId, key: &str) -> Result<AbilityReadiness, GameError> {
        let entity = self.entity_of(id)?;
        if self.world.get::<Health>(entity).is_none_or(|hp| hp.current <= 0.0) { return Ok(AbilityReadiness::Dead); }
        let slots = self.world.get::<AbilitySlots>(entity)
            .ok_or_else(|| GameError::InvalidCommand("entity does not support abilities".into()))?;
        slots.readiness(key, self.entity_resources(id)?)
    }
    /// Payment and cooldown commit together, then the existing event is emitted.
    pub fn activate_ability(&mut self, id: ObjectId, key: &str) -> Result<bool, GameError> {
        if self.ability_readiness(id, key)? != AbilityReadiness::Ready { return Ok(false); }
        let entity = self.entity_of(id)?;
        let activated = {
            let mut query = self.world.query::<(&mut AbilitySlots, &mut ResourceBank)>();
            let (mut slots, mut resources) = query.get_mut(&mut self.world, entity)
                .map_err(|_| GameError::InvalidCommand("entity has no ability storage".into()))?;
            slots.activate(key, &mut resources)?
        };
        if activated { self.events.push(GameEvent::AbilityActivated { object: id, key: key.to_owned() }); }
        Ok(activated)
    }
    pub fn ability_cooldown_remaining(&self, id: ObjectId, key: &str) -> Option<f32> {
        let entity = *self.entities.get(&id)?;
        self.world.get::<AbilitySlots>(entity)?.remaining(key, self.tick)
    }

    /// Apply/refresh a named periodic damage source. Faction relation is checked
    /// once, at application. Existing effects survive source despawn/side changes.
    pub fn apply_periodic_damage(
        &mut self,
        target: ObjectId,
        source: Option<ObjectId>,
        key: String,
        damage: f32,
        duration_seconds: f32,
        interval_seconds: f32,
        kind: Option<String>,
    ) -> Result<bool, GameError> {
        if key.is_empty() || key.len() > 128 || !damage.is_finite() || damage < 0.0 {
            return Err(GameError::InvalidCommand("invalid periodic effect".into()));
        }
        if let Some(ref kind) = kind {
            if kind.is_empty() || kind.len() > 128 {
                return Err(GameError::InvalidCommand("invalid damage type".into()));
            }
        }
        let duration_ticks = seconds_to_ticks(duration_seconds, self.tick.hertz())?;
        let interval_ticks = seconds_to_ticks(interval_seconds, self.tick.hertz())?;
        let target_entity = self.entity_of(target)?;
        if self
            .world
            .get::<Health>(target_entity)
            .is_none_or(|hp| hp.current <= 0.0)
        {
            return Ok(false);
        }
        if let Some(source_id) = source {
            self.entity_of(source_id)?;
            if !self.can_damage(source_id, target)? {
                return Ok(false);
            }
        }
        let mut statuses = self
            .world
            .get_mut::<StatusEffects>(target_entity)
            .ok_or_else(|| GameError::InvalidCommand("target has no status storage".into()))?;
        statuses.periodic.insert(
            key.clone(),
            PeriodicDamage {
                source,
                damage,
                kind,
                interval_ticks,
                until_next_tick: interval_ticks,
                remaining_ticks: duration_ticks,
            },
        );
        self.events.push(GameEvent::StatusApplied {
            target,
            source,
            key,
        });
        Ok(true)
    }

    pub fn remove_periodic_damage(
        &mut self,
        target: ObjectId,
        key: &str,
    ) -> Result<bool, GameError> {
        let entity = self.entity_of(target)?;
        let removed = self
            .world
            .get_mut::<StatusEffects>(entity)
            .ok_or_else(|| GameError::InvalidCommand("target has no status storage".into()))?
            .periodic
            .remove(key)
            .is_some();
        if removed {
            self.events.push(GameEvent::StatusRemoved {
                target,
                key: key.to_owned(),
            });
        }
        Ok(removed)
    }

    pub fn has_periodic_damage(&self, target: ObjectId, key: &str) -> bool {
        self.entities
            .get(&target)
            .and_then(|entity| self.world.get::<StatusEffects>(*entity))
            .is_some_and(|effects| effects.periodic.contains_key(key))
    }

    fn status_tick(&mut self) -> Result<(), GameError> {
        let mut due = Vec::new();
        let mut expired = Vec::new();
        let mut query = self
            .world
            .query::<(&Identity, &Health, &mut StatusEffects)>();
        for (identity, health, mut effects) in query.iter_mut(&mut self.world) {
            // Timers still expire on dead actors, but damage is skipped below.
            let _ = health;
            effects.tick(identity.public_id, &mut due, &mut expired);
        }
        // Sort by entity and effect key to keep event ordering deterministic even
        // if Bevy iteration/storage order changes in a future release.
        due.sort_by(|a, b| (a.target.0, &a.key).cmp(&(b.target.0, &b.key)));
        expired.sort_by(|a, b| (a.0.0, &a.1).cmp(&(b.0.0, &b.1)));
        for effect in due {
            if self.health(effect.target).is_none_or(|hp| hp <= 0.0) {
                continue;
            }
            let entity = self.entity_of(effect.target)?;
            let start = self.events.len();
            self.deal_damage(entity, effect.damage, effect.kind.as_deref(), effect.source)?;
            let mut applied = 0.0;
            // The common damage routine emits its Damage event before optional Died.
            if let Some(GameEvent::Damage { source, amount, .. }) = self.events.get_mut(start) {
                *source = effect.source;
                applied = *amount;
            }
            self.events.push(GameEvent::StatusTick {
                target: effect.target,
                source: effect.source,
                key: effect.key,
                amount: applied,
            });
        }
        for (target, key) in expired {
            self.events.push(GameEvent::StatusExpired { target, key });
        }
        Ok(())
    }

    /// Public ID -> authored definition ID, without exposing ECS Entity handles.
    pub fn definition_id_of(&self, id: ObjectId) -> Option<&str> {
        let entity = self.entities.get(&id)?;
        let identity = self.world.get::<Identity>(*entity)?;
        self.definitions.get(identity.definition_key).map(|def| def.id.as_str())
    }

    /// Dispatch a *snapshot* of the pending events. Effects are queued then
    /// applied after all handlers, and their new events wait for a later dispatch.
    /// On script failure, the snapshot is restored for caller-controlled recovery.
    pub fn dispatch_lua_events(
        &mut self,
        lua: &crate::scripting::LuaRuntime,
    ) -> Result<usize, GameError> {
        lua.sync_scene(self)?;
        self.collect_script_animation_events();
        let batch = std::mem::take(&mut self.events);
        if batch.is_empty() {
            return Ok(0);
        }
        if let Err(err) = lua.dispatch_events(&batch, self.tick_index) {
            let mut restored = batch;
            restored.append(&mut self.events);
            self.events = restored;
            lua.clear_commands()?;
            return Err(err);
        }
        let count = batch.len();
        let mut api = GameApi::default();
        for command in lua.take_commands()? {
            api.push(command);
        }
        self.apply(&mut api)?;
        Ok(count)
    }

    /// Drain pending events and dispatch per-entity lifecycle Lua hooks.
    /// New commands take effect only after all callbacks have completed.
    /// A failed callback restores the original event batch and clears commands.
    pub fn dispatch_script_events(
        &mut self,
        lua: &crate::scripting::LuaRuntime,
    ) -> Result<usize, GameError> {
        self.dispatch_script_events_internal(lua, false)
    }

    fn collect_script_animation_events(&mut self) {
        let signals = self.drain_animation_events();
        self.events.extend(signals.into_iter().map(|event| GameEvent::AnimationSignal {
            object: event.object, name: event.signal.name, payload: event.signal.payload, frame: event.signal.frame,
        }));
    }

    /// Keep global lifecycle history intact, but never run an object's stale
    /// spawn/death/animation callback after that object has been removed.
    /// Despawn hooks remain available for scene-owned cleanup.
    fn live_behavior_events(&self, batch: &[GameEvent]) -> Vec<GameEvent> {
        batch.iter().filter(|event| match event {
            GameEvent::Spawned(id) | GameEvent::Died(id) => self.contains(*id),
            GameEvent::AnimationSignal { object, .. } => self.contains(*object),
            GameEvent::Interaction { target, .. } => self.contains(*target),
            _ => true,
        }).cloned().collect()
    }

    fn dispatch_script_events_internal(
        &mut self,
        lua: &crate::scripting::LuaRuntime,
        run_updates: bool,
    ) -> Result<usize, GameError> {
        lua.sync_scene(self)?;
        self.collect_script_animation_events();
        let batch = std::mem::take(&mut self.events);
        let behavior_events = self.live_behavior_events(&batch);
        let active: Vec<ObjectId> = if run_updates {
            self.active_objects()
        } else {
            Vec::new()
        };
        // Resolve authored IDs before entering Lua, while only immutable world
        // access is needed. The factory executes outside any ECS iteration.
        let spawned: Vec<(ObjectId, String)> = batch.iter().filter_map(|event| {
            if let GameEvent::Spawned(id) = event {
                self.definition_id_of(*id).map(|name| (*id, name.to_owned()))
            } else {
                None
            }
        }).collect();
        let result = lua.auto_bind_spawned(&spawned)
            .and_then(|()| lua.dispatch_events(&batch, self.tick_index))
            .and_then(|()| lua.dispatch_entity_behaviors(&behavior_events, &active, self.tick_index, self.tick.seconds()));
        if let Err(error) = result {
            let mut restored = batch;
            restored.append(&mut self.events);
            self.events = restored;
            lua.clear_commands()?;
            return Err(error);
        }
        let count = batch.len();
        let mut api = GameApi::default();
        for command in lua.take_commands()? {
            api.push(command);
        }
        self.apply(&mut api)?;
        Ok(count)
    }

    /// Dispatch lifecycle callbacks in resilient mode. Faults from individual
    /// behaviors are reported and quarantined without stopping other objects.
    /// Factory failures and global event listener errors remain fatal and
    /// restore the unprocessed event batch, as in the strict API.
    pub fn dispatch_script_events_resilient(
        &mut self,
        lua: &crate::scripting::LuaRuntime,
        run_updates: bool,
    ) -> Result<Vec<crate::scripting::ScriptFault>, GameError> {
        lua.sync_scene(self)?;
        self.collect_script_animation_events();
        let batch = std::mem::take(&mut self.events);
        let behavior_events = self.live_behavior_events(&batch);
        let active: Vec<ObjectId> = if run_updates {
            self.active_objects()
        } else {
            Vec::new()
        };
        let spawned: Vec<(ObjectId, String)> = batch.iter().filter_map(|event| {
            if let GameEvent::Spawned(id) = event {
                self.definition_id_of(*id).map(|name| (*id, name.to_owned()))
            } else {
                None
            }
        }).collect();
        let result = lua.auto_bind_spawned(&spawned)
            .and_then(|()| lua.dispatch_events(&batch, self.tick_index))
            .and_then(|()| lua.dispatch_entity_behaviors_resilient(
                &behavior_events, &active, self.tick_index, self.tick.seconds(),
            ));
        let faults = match result {
            Ok(faults) => faults,
            Err(error) => {
                let mut restored = batch;
                restored.append(&mut self.events);
                self.events = restored;
                lua.clear_commands()?;
                return Err(error);
            }
        };
        let mut api = GameApi::default();
        for command in lua.take_commands()? {
            api.push(command);
        }
        self.apply(&mut api)?;
        Ok(faults)
    }

    /// Dispatch global subscriptions, project factories and per-entity hooks
    /// with independent error quarantine. Core engine errors remain fatal.
    /// A command emitted by a failed Lua callback is never applied to ECS.
    pub fn dispatch_script_events_diagnostic(
        &mut self,
        lua: &crate::scripting::LuaRuntime,
        run_updates: bool,
    ) -> Result<crate::scripting::ScriptDispatchReport, GameError> {
        lua.sync_scene(self)?;
        self.collect_script_animation_events();
        let batch = std::mem::take(&mut self.events);
        let behavior_events = self.live_behavior_events(&batch);
        let active: Vec<ObjectId> = if run_updates {
            self.active_objects()
        } else {
            Vec::new()
        };
        let spawned: Vec<(ObjectId, String)> = batch.iter().filter_map(|event| {
            if let GameEvent::Spawned(id) = event {
                self.definition_id_of(*id).map(|name| (*id, name.to_owned()))
            } else {
                None
            }
        }).collect();
        let result = (|| {
            let mut runtime_faults = lua.auto_bind_spawned_diagnostic(&spawned)?;
            runtime_faults.extend(lua.dispatch_events_diagnostic(&batch, self.tick_index)?);
            let entity_faults = lua.dispatch_entity_behaviors_resilient(
                &behavior_events, &active, self.tick_index, self.tick.seconds(),
            )?;
            Ok::<_, GameError>(crate::scripting::ScriptDispatchReport {
                runtime_faults,
                entity_faults,
            })
        })();
        let report = match result {
            Ok(report) => report,
            Err(error) => {
                let mut restored = batch;
                restored.append(&mut self.events);
                self.events = restored;
                lua.clear_commands()?;
                return Err(error);
            }
        };
        let mut api = GameApi::default();
        for command in lua.take_commands()? {
            api.push(command);
        }
        self.apply(&mut api)?;
        Ok(report)
    }

    /// Fixed simulation tick with isolated global, factory and entity hooks.
    /// Lua target predicate errors from `step_with_lua` still remain fatal.
    pub fn step_scripted_diagnostic(
        &mut self,
        lua: &crate::scripting::LuaRuntime,
    ) -> Result<crate::scripting::ScriptDispatchReport, GameError> {
        let before = self.tick_index;
        self.step_with_lua(lua)?;
        let advanced = self.tick_index != before;
        let report = self.profile_lua(|game| game.dispatch_script_events_diagnostic(lua, advanced))?;
        self.profile_script_faults(report.runtime_faults.len().saturating_add(report.entity_faults.len()));
        Ok(report)
    }

    /// Fixed ECS tick with quarantined entity-script failures.
    /// The returned faults should be displayed in the editor's diagnostics.
    pub fn step_scripted_resilient(
        &mut self,
        lua: &crate::scripting::LuaRuntime,
    ) -> Result<Vec<crate::scripting::ScriptFault>, GameError> {
        let before = self.tick_index;
        self.step_with_lua(lua)?;
        let advanced = self.tick_index != before;
        let faults = self.profile_lua(|game| game.dispatch_script_events_resilient(lua, advanced))?;
        self.profile_script_faults(faults.len());
        Ok(faults)
    }

    /// Execute an ECS tick followed by global and per-entity Lua callbacks.
    /// Lua-issued changes are applied after the tick and become visible to the
    /// following simulation tick, never during an ECS iteration.
    pub fn step_scripted(&mut self, lua: &crate::scripting::LuaRuntime) -> Result<(), GameError> {
        let before = self.tick_index;
        self.step_with_lua(lua)?;
        let advanced = self.tick_index != before;
        self.profile_lua(|game| game.dispatch_script_events_internal(lua, advanced))?;
        Ok(())
    }

    /// Wall-clock adapter for `step_scripted`, with bounded catch-up ticks.
    pub fn advance_seconds_scripted(
        &mut self,
        elapsed: f64,
        max_steps: u32,
        lua: &crate::scripting::LuaRuntime,
    ) -> Result<u32, GameError> {
        if !elapsed.is_finite() || elapsed < 0.0 || !(self.accumulated_seconds + elapsed).is_finite() {
            return Err(GameError::InvalidCommand(
                "elapsed time must be finite and >= 0".into(),
            ));
        }
        if max_steps == 0 || self.scene.status() != SceneStatus::Running {
            return Ok(0);
        }
        self.accumulated_seconds += elapsed;
        let dt = 1.0 / f64::from(self.tick.hertz());
        let mut count = 0;
        while self.accumulated_seconds + 1e-10 >= dt && count < max_steps && self.scene.status() == SceneStatus::Running {
            self.step_scripted(lua)?;
            self.accumulated_seconds = (self.accumulated_seconds - dt).max(0.);
            count += 1;
        }
        Ok(count)
    }

    /// Transfer automatic attack ownership to the animation adapter. A normal
    /// Weapon and an animation driver cannot coexist on the same actor.
    #[cfg(feature = "td-toolkit")]
    pub(crate) fn claim_animation_attack(&mut self, id: ObjectId) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        if self.world.get::<Health>(entity).is_none() || self.animation_state(id).is_none() {
            return Err(GameError::InvalidCommand("animation attack requires an animated actor".into()));
        }
        self.world.entity_mut(entity).remove::<Weapon>();
        self.world.entity_mut(entity).insert(AttackDriver::Animation);
        Ok(())
    }
    #[cfg(feature = "td-toolkit")]
    pub(crate) fn animation_attack_owned(&self, id: ObjectId) -> bool {
        self.entities.get(&id).is_some_and(|e| self.world.get::<AttackDriver>(*e).is_some())
    }
    pub fn remove_weapon(&mut self, id: ObjectId) -> Result<(), GameError> {
        let entity = self.entity_of(id)?;
        self.world.entity_mut(entity).remove::<Weapon>();
        Ok(())
    }

    /// Every projectile is a normal ECS entity with an ID, transform and faction.
    /// Its faction is snapshotted when fired, so a projectile can outlive its owner.
    pub fn fire_projectile(
        &mut self,
        source: ObjectId,
        direction: (f32, f32),
        damage: f32,
        speed: f32,
        radius: f32,
        lifetime: f32,
        kind: Option<String>,
    ) -> Result<ObjectId, GameError> {
        let from = self
            .position(source)
            .ok_or(GameError::UnknownEntity(source.0))?;
        self.fire_projectile_from(
            source, from, direction, damage, speed, radius, lifetime, kind,
        )
    }

    /// Variant of `fire_projectile` that uses an explicit world-space spawn point.
    /// This is useful for PAM-driven muzzle offsets while preserving the same
    /// validated combat logic and projectile ECS entity type.
    pub fn fire_projectile_from(
        &mut self,
        source: ObjectId,
        from: WorldPosition,
        direction: (f32, f32),
        damage: f32,
        speed: f32,
        radius: f32,
        lifetime: f32,
        kind: Option<String>,
    ) -> Result<ObjectId, GameError> {
        let faction = self
            .faction(source)
            .ok_or(GameError::UnknownEntity(source.0))?
            .to_owned();
        let lane = self.combat_lane(source);
        let length = direction.0.hypot(direction.1);
        if !from.x.is_finite()
            || !from.y.is_finite()
            || !length.is_finite()
            || length <= 0.0
            || !damage.is_finite()
            || damage < 0.0
            || !speed.is_finite()
            || speed <= 0.0
            || !radius.is_finite()
            || radius < 0.0
            || !lifetime.is_finite()
            || lifetime <= 0.0
            || kind.as_ref().is_some_and(|v| v.is_empty() || v.len() > 128)
        {
            return Err(GameError::InvalidCommand(
                "invalid projectile parameters".into(),
            ));
        }
        let id = ObjectId(self.next_id);
        self.next_id += 1;
        let entity = self
            .world
            .spawn((
                Identity {
                    public_id: id,
                    definition_key: usize::MAX,
                },
                from,
                LocalTransform::translation(from.x, from.y),
                OnParentRemoved::default(),
                Faction(faction),
                Projectile {
                    owner: source,
                    direction_x: direction.0 / length,
                    direction_y: direction.1 / length,
                    damage,
                    speed,
                    radius,
                    remaining_seconds: lifetime,
                    damage_kind: kind,
                },
            ))
            .id();
        if let Some(lane) = lane {
            self.world.entity_mut(entity).insert(CombatLane(lane));
        }
        self.entities.insert(id, entity);
        self.events.push(GameEvent::Spawned(id));
        Ok(id)
    }

    pub fn is_projectile(&self, id: ObjectId) -> bool {
        self.entities
            .get(&id)
            .is_some_and(|entity| self.world.get::<Projectile>(*entity).is_some())
    }

    /// Automated attacks have stable (ID) update order and respect faction rules.
    fn combat_tick(
        &mut self,
        dt: f32,
        lua: Option<&crate::scripting::LuaRuntime>,
    ) -> Result<(), GameError> {
        let mut owners: Vec<ObjectId> = self
            .entities
            .iter()
            .filter_map(|(&id, &entity)| self.world.get::<Weapon>(entity).map(|_| id))
            .collect();
        owners.sort_by_key(|id| id.0);
        if owners.is_empty() { return self.projectile_tick(dt); }
        // Build once per weapon phase. Direct damage does not move actors;
        // newly fired projectiles cannot become targets in this phase.
        let mut actor_ids: Vec<_> = self.entities.iter().filter_map(|(&id, &entity)| {
            (self.world.get::<Health>(entity).is_some() && !self.is_projectile(id)).then_some(id)
        }).collect();
        actor_ids.sort_unstable_by_key(|id| id.0);
        let index = SpatialIndex::new(actor_ids.iter().map(|&id| self.position(id)
            .and_then(|p| Bounds::around((p.x,p.y), (0.,0.)))));
        for owner in owners {
            let entity = match self.entities.get(&owner).copied() {
                Some(v) => v,
                None => continue,
            };
            if self
                .world
                .get::<Health>(entity)
                .is_none_or(|hp| hp.current <= 0.0)
            {
                continue;
            }
            let (spec, ready) = {
                let mut weapon = self.world.get_mut::<Weapon>(entity).expect("weapon");
                weapon.remaining_seconds = (weapon.remaining_seconds - dt).max(0.0);
                (weapon.spec.clone(), weapon.remaining_seconds <= 0.0)
            };
            if !ready {
                continue;
            }
            let profile = self
                .targeting_profile(owner)
                .cloned()
                .unwrap_or_else(|| TargetingProfile::circle(spec.range));
            let origin = self.position(owner).expect("owner position");
            let ids = index.query(Bounds::detection((origin.x,origin.y), profile.detection))
                .into_iter().map(|i| actor_ids[i]);
            let predicate = self.target_predicates.get(&owner).cloned();
            let mut candidates = self.query_target_candidates_from_ids(owner, &profile, ids, |_| true)?;
            // Lua sees every built-in candidate even when a Rust predicate
            // rejects one. Keep that contract without a second ECS query.
            let lua_candidates = (predicate.is_some() && self.lua_target_predicates.contains_key(&owner))
                .then(|| candidates.clone());
            if let Some(test) = predicate {
                candidates.sort_unstable_by_key(|c| c.id.0);
                candidates.retain(|c| test(c));
                sort_candidates(&mut candidates, profile.selection);
            }
            if let Some(name) = self.lua_target_predicates.get(&owner) {
                let runtime = lua.ok_or_else(|| {
                    GameError::Script(format!("Lua target predicate '{name}' requires step_with_lua"))
                })?;
                let lua_approved: std::collections::HashSet<_> = runtime
                    .filter_target_candidates(lua_candidates.as_deref().unwrap_or(&candidates), name)?
                    .into_iter().collect();
                candidates.retain(|c| lua_approved.contains(&c.id));
            }
            let Some(target) = candidates.first().map(|c| c.id) else {
                continue;
            };
            let damage = self.attack_damage(owner).unwrap_or(0.0);
            if damage <= 0.0 {
                continue;
            }
            let start = self.position(owner).expect("owner position");
            let end = self.position(target).expect("target position");
            self.events.push(GameEvent::AttackFired {
                source: owner,
                target,
            });
            // A projectile cannot be aimed along a zero-length vector. In that
            // degenerate case resolve the already-selected target immediately.
            if spec.projectile_speed == 0.0 || (end.x == start.x && end.y == start.y) {
                self.damage_from(owner, target, damage, spec.damage_kind.as_deref())?;
            } else {
                self.fire_projectile(
                    owner,
                    (end.x - start.x, end.y - start.y),
                    damage,
                    spec.projectile_speed,
                    spec.projectile_radius,
                    spec.projectile_lifetime,
                    spec.damage_kind,
                )?;
            }
            if let Some(mut weapon) = self.world.get_mut::<Weapon>(entity) {
                weapon.remaining_seconds = spec.interval_seconds;
            }
        }
        self.projectile_tick(dt)
    }

    fn projectile_tick(&mut self, dt: f32) -> Result<(), GameError> {
        let mut projectiles: Vec<ObjectId> = self
            .entities
            .iter()
            .filter_map(|(&id, &entity)| self.world.get::<Projectile>(entity).map(|_| id))
            .collect();
        projectiles.sort_by_key(|id| id.0);
        if projectiles.is_empty() { return Ok(()); }
        // Snapshot candidates first: mutable world updates must not invalidate
        // an ECS iterator. Dead actors and projectile entities are not targets.
        let mut targets: Vec<(ObjectId, (f32, f32), (f32, f32))> = self
            .entities
            .iter()
            .filter_map(|(&id, &entity)| {
                let hp = self.world.get::<Health>(entity)?;
                if hp.current <= 0.0 {
                    return None;
                }
                let pos = self.world.get::<WorldPosition>(entity)?;
                let half = self
                    .world
                    .get::<Collider>(entity)
                    .map(|c| (c.half_width, c.half_height))
                    .unwrap_or((0.0, 0.0));
                Some((id, self.collider_center(entity, *pos), half))
            })
            .collect();
        targets.sort_by_key(|t| t.0.0);
        let index = SpatialIndex::new(targets.iter().map(|&(_,center,half)| Bounds::around(center,half)));
        for id in projectiles {
            let entity = match self.entities.get(&id).copied() {
                Some(v) => v,
                None => continue,
            };
            let projectile = self
                .world
                .get::<Projectile>(entity)
                .expect("projectile")
                .clone();
            let from = self.position(id).expect("projectile position");
            // A projectile expires at its exact lifetime, never travelling past it.
            let travel_time = dt.min(projectile.remaining_seconds);
            let lateral = self
                .world
                .get::<SineTrajectory>(entity)
                .map(|trajectory| trajectory.lateral_delta(travel_time))
                .unwrap_or(0.0);
            let to = (
                from.x + projectile.direction_x * projectile.speed * travel_time
                    - projectile.direction_y * lateral,
                from.y
                    + projectile.direction_y * projectile.speed * travel_time
                    + projectile.direction_x * lateral,
            );
            let mut nearest: Option<(f32, ObjectId)> = None;
            let lane = self.combat_lane(id);
            for i in index.query(Bounds::swept((from.x,from.y),to,projectile.radius)) {
                let (target, center, half) = targets[i];
                // A tagged projectile only collides with targets on its launch lane.
                if lane.is_some() && self.combat_lane(target) != lane { continue; }
                if self.health(target).is_none_or(|hp| hp <= 0.0) {
                    continue;
                }
                if target == projectile.owner {
                    continue;
                }
                if !self.can_damage(id, target)? {
                    continue;
                }
                if let Some(t) =
                    segment_aabb_t((from.x, from.y), to, center, half, projectile.radius)
                {
                    if nearest.is_none_or(|(best_t, best_id)| {
                        t < best_t || (t == best_t && target.0 < best_id.0)
                    }) {
                        nearest = Some((t, target));
                    }
                }
            }
            if let Some((t, target)) = nearest {
                let hit_x = from.x + (to.0 - from.x) * t;
                let hit_y = from.y + (to.1 - from.y) * t;
                self.set_transform(id, LocalTransform::translation(hit_x, hit_y))?;
                // Preserve the owner in the damage event if still alive and still
                // on this projectile's original faction; otherwise use projectile ID.
                let source = if self.contains(projectile.owner)
                    && self.faction(projectile.owner) == self.faction(id)
                {
                    projectile.owner
                } else {
                    id
                };
                self.damage_from(
                    source,
                    target,
                    projectile.damage,
                    projectile.damage_kind.as_deref(),
                )?;
                self.events.push(GameEvent::ProjectileHit {
                    projectile: id,
                    target,
                });
                self.despawn(id)?;
            } else {
                self.set_transform(id, LocalTransform::translation(to.0, to.1))?;
                if travel_time >= projectile.remaining_seconds {
                    self.events.push(GameEvent::ProjectileExpired(id));
                    self.despawn(id)?;
                } else {
                    if let Some(mut stored) = self.world.get_mut::<Projectile>(entity) {
                        stored.remaining_seconds -= travel_time;
                    }
                    if let Some(mut trajectory) = self.world.get_mut::<SineTrajectory>(entity) {
                        trajectory.elapsed += travel_time;
                    }
                }
            }
        }
        Ok(())
    }

    fn entity_of(&self, id: ObjectId) -> Result<Entity, GameError> {
        self.entities
            .get(&id)
            .copied()
            .ok_or(GameError::UnknownEntity(id.0))
    }
    fn sync_transforms(&mut self) -> Result<(), GameError> {
        let mut ids: Vec<_> = self.entities.keys().copied().collect();
        ids.sort_unstable_by_key(|id| id.0);
        let mut roots = Vec::new();
        let mut children: HashMap<ObjectId, Vec<ObjectId>> = HashMap::new();
        for id in ids {
            if let Some(parent) = self.parent(id) {
                children.entry(parent).or_default().push(id);
            } else { roots.push(id); }
        }
        // Reverse insertion preserves the previous sorted depth-first order.
        let mut stack: Vec<(ObjectId, Option<LocalTransform>)> = roots.into_iter().rev().map(|id| (id,None)).collect();
        while let Some((id,parent)) = stack.pop() {
            let entity = self.entity_of(id)?;
            let local = *self.world.get::<LocalTransform>(entity).expect("local transform");
            let global = parent.map(|p| p.compose(local)).unwrap_or(local);
            {
                let mut pos = self.world.get_mut::<WorldPosition>(entity).expect("world position");
                pos.x = global.x;
                pos.y = global.y;
            }
            if let Some(branch) = children.get(&id) {
                stack.extend(branch.iter().rev().map(|&child| (child,Some(global))));
            }
        }
        Ok(())
    }
    fn update_collisions(&mut self) {
        let mut colliders = Vec::new();
        for (&id, &entity) in &self.entities {
            if self.lifecycle_state(id) != LifecycleState::Active { continue; }
            if let (Some(pos), Some(hitbox)) = (self.world.get::<WorldPosition>(entity), self.world.get::<Collider>(entity)) {
                let center = self.collider_center(entity, *pos);
                if !center.0.is_finite() || !center.1.is_finite() { continue; }
                colliders.push(ColliderSnapshot { id, center, collider: *hitbox,
                    filter: self.world.get::<CollisionFilter>(entity).copied().unwrap_or_default() });
            }
        }
        self.contacts.update(colliders, &mut self.events);
    }

    /// Set a validated level timeline. This pre3 method does not clear existing entities.
    pub fn install_level(&mut self, source: &str) -> Result<(), GameError> {
        if self.project_adapter { return Err(GameError::InvalidCommand("project adapter owns the level timeline".into())); }
        let timeline = LevelTimeline::compile_toml(source, &self.definitions, self.tick)?;
        self.timeline = Some(timeline);
        self.process_due_spawns()
    }
    pub fn level_pending_spawns(&self) -> Option<usize> {
        self.timeline.as_ref().map(LevelTimeline::pending)
    }
    fn process_due_spawns(&mut self) -> Result<(), GameError> {
        let events = self
            .timeline
            .as_mut()
            .map(LevelTimeline::pop_due)
            .unwrap_or_default();
        for event in events {
            self.spawn_key(event.definition_key, event.position)?;
        }
        Ok(())
    }
    fn require_plain_tick(&self) -> Result<(), GameError> {
        if self.scene.status() == SceneStatus::Running && (self.project_adapter || self.entities.values()
            .any(|entity| self.world.get::<AttackDriver>(*entity).is_some())) {
            return Err(GameError::InvalidCommand("simulation requires its project or animation adapter".into()));
        }
        Ok(())
    }
    pub fn step(&mut self) -> Result<(), GameError> {
        self.step_internal(None, true, |_, _| Ok(()))
    }

    /// Execute one deterministic tick with Lua predicate support.
    /// The Lua VM receives snapshots only; it cannot directly mutate the ECS world.
    pub fn step_with_lua(&mut self, lua: &crate::scripting::LuaRuntime) -> Result<(), GameError> {
        self.step_internal(Some(lua), true, |_, _| Ok(()))
    }

    #[cfg(feature = "td-toolkit")]
    pub(crate) fn step_with_hooks(&mut self, hook: impl for<'a> FnMut(&mut Game, TickPhase<'a>) -> Result<(), GameError>) -> Result<(), GameError> {
        self.step_internal(None, false, hook)
    }
    fn step_internal(
        &mut self,
        lua: Option<&crate::scripting::LuaRuntime>,
        require_plain: bool,
        hook: impl for<'a> FnMut(&mut Game, TickPhase<'a>) -> Result<(), GameError>,
    ) -> Result<(), GameError> {
        let start = self.profile_start();
        let before = self.tick_index;
        let result = (|| {
            if require_plain { self.require_plain_tick()?; }
            self.step_inner(lua, hook)
        })();
        let advanced = self.tick_index != before;
        if let (Some(report), Some(start)) = (&mut self.profile, start) {
            report.record_core(start, advanced, result.is_err());
        }
        result
    }
    fn step_inner(
        &mut self,
        lua: Option<&crate::scripting::LuaRuntime>,
        mut hook: impl for<'a> FnMut(&mut Game, TickPhase<'a>) -> Result<(), GameError>,
    ) -> Result<(), GameError> {
        if self.scene.status() != SceneStatus::Running { return Ok(()); }
        let phase = self.profile_start();
        if let Some(lua) = lua { lua.sync_scene(self)?; }
        // Reject missing Lua before mutating any tick state.
        if lua.is_none()
            && self.lua_target_predicates.keys().any(|id| {
                self.entities.get(id).is_some_and(|entity| {
                    self.world.get::<Weapon>(*entity).is_some()
                        && self
                            .world
                            .get::<Health>(*entity)
                            .is_some_and(|hp| hp.current > 0.0)
                })
            })
        {
            return Err(GameError::Script(
                "automatic Lua targeting requires step_with_lua".into(),
            ));
        }
        // Wave spawning is fixed-tick, not tied to the rendering frame rate.
        let due = self.timeline.as_mut().map(LevelTimeline::tick).unwrap_or_default();
        let mut spawned = Vec::with_capacity(due.len());
        for event in due {
            let id = self.spawn_key(event.definition_key, event.position)?;
            spawned.push((id, event));
        }
        hook(self, TickPhase::Before(&spawned))?;
        let dt = self.tick.seconds();
        // Ability timers advance by simulation time, never by render-frame time.
        {
            let mut abilities = self.world.query::<&mut AbilitySlots>();
            for mut slots in abilities.iter_mut(&mut self.world) {
                slots.advance();
            }
        }
        self.profile_stage(TickStage::Preparation, phase);
        let phase = self.profile_start();
        // Update local transforms, then propagate parent transforms through the tree.
        // The default direction remains left for legacy PvZ definitions.
        let mut moved = Vec::new();
        let mut query = self.world.query::<(
            &Identity,
            &mut LocalTransform,
            &mut Velocity,
            &MoveDirection,
            Option<&Acceleration>,
            &mut SpeedEffects,
            &mut InstanceData,
            &Health,
        )>();
        for (identity, mut local, mut velocity, direction, acceleration, mut effects, mut data, health) in
            query.iter_mut(&mut self.world)
        {
            if health.current <= 0. { continue; }
            if let Some(a) = acceleration {
                // Acceleration acts on the velocity magnitude along its movement direction.
                let dir = (direction.x * direction.x + direction.y * direction.y).sqrt();
                if dir > 0.0 {
                    velocity.units_per_second = (velocity.units_per_second
                        + (a.x * direction.x + a.y * direction.y) / dir * dt)
                        .max(0.0);
                }
            }
            let multiplier = effects
                .active
                .iter()
                .fold(1.0_f32, |value, e| value * e.multiplier);
            if let Some(path) = self.paths.get_mut(&identity.public_id) {
                let old = (local.x, local.y);
                // Work with independent coordinates: borrowing two fields through
                // Bevy's Mut<LocalPosition> simultaneously triggers E0499.
                let (mut x, mut y) = (local.x, local.y);
                path.advance(
                    &mut x,
                    &mut y,
                    velocity.units_per_second * multiplier * dt,
                );
                local.x = x;
                local.y = y;
                if (local.x, local.y) != old {
                    moved.push(identity.public_id);
                }
            } else {
                let length = (direction.x * direction.x + direction.y * direction.y).sqrt();
                if length > 0.0 {
                    let distance = velocity.units_per_second * multiplier * dt / length;
                    local.x += direction.x * distance;
                    local.y += direction.y * distance;
                    if distance != 0.0 {
                        moved.push(identity.public_id);
                    }
                }
            }
            for effect in &mut effects.active {
                effect.remaining_seconds -= dt;
            }
            effects.active.retain(|e| e.remaining_seconds > 0.0);
            data.formula.advance(dt as f64);
        }
        self.sync_transforms()?;
        let moved_ids: std::collections::HashSet<ObjectId> = moved.iter().copied().collect();
        moved.sort_by_key(|id| id.0);
        for id in moved {
            if let Some(p) = self.position(id) {
                self.events.push(GameEvent::Moved {
                    object: id,
                    x: p.x,
                    y: p.y,
                });
            }
        }
        self.profile_stage(TickStage::Movement, phase);
        let phase = self.profile_start();
        // Timed effects apply after movement, before weapon attacks.
        self.status_tick()?;
        self.profile_stage(TickStage::Status, phase);
        // Ordering: movement -> transform propagation -> periodic effects -> automatic combat ->
        // collision contacts -> animation. The projectile phase uses swept hits.
        let phase = self.profile_start();
        self.combat_tick(dt, lua)?;
        self.profile_stage(TickStage::Combat, phase);
        let phase = self.profile_start();
        self.update_collisions();
        self.profile_stage(TickStage::Collision, phase);
        let phase = self.profile_start();
        self.tick_index += 1;
        self.update_animation_controllers(&moved_ids)?;
        let events =
            animation_tick(&mut self.world, dt as f64).map_err(GameError::InvalidCommand)?;
        self.animation_events.extend(events);
        self.profile_stage(TickStage::Animation, phase);
        let phase = self.profile_start();
        let expired = self.scene.tick();
        for key in &expired {
            self.events.push(GameEvent::SceneTimerElapsed { scene: self.scene.id().into(), key: key.clone() });
        }
        hook(self, TickPhase::After(&expired))?;
        let before = self.scene.status();
        if let Some(victory) = self.scene.outcome_with(|condition| self.matches_world_rule(condition)) {
            self.scene.finish(victory);
        }
        self.report_scene_status(before);
        self.profile_stage(TickStage::SceneRules, phase);
        Ok(())
    }
}
fn sample_initial(
    formula: &mut FormulaState,
    definition: &PreparedDefinition,
    key: &str,
    fallback: f32,
) -> Result<f32, GameError> {
    if !definition.formulas.contains_key(key) {
        return Ok(fallback);
    }
    let value = formula.sample(definition, key)?;
    if !value.is_finite() || value < 0.0 || value > f32::MAX as f64 {
        return Err(GameError::InvalidCommand(format!(
            "invalid computed '{key}': {value}"
        )));
    }
    Ok(value as f32)
}

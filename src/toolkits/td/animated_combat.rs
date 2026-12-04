//! Reusable headless lane combat controller for ranged and approaching melee actors.
//! Owns only attack scheduling/state. Health, projectiles, faction checks, animation
//! and movement remain in Game. No hard-coded definition IDs or Bevy renderer.
//! The host registers participants; target selection is deterministic and independent of rendering.
use crate::{Game, GameError, GameApi, WorldPosition, api::ObjectId,
    visual::{AtlasResolver, AttachmentRegistry}};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, serde::Serialize)]
pub struct RangedAttack {
    pub clip: String,
    pub idle: String,
    pub event: String,
    pub socket: String,
    pub interval: f32,
    pub initial_delay: f32,
    pub range: f32,
    pub lane_tolerance: f32,
    pub speed: f32,
    pub radius: f32,
    pub lifetime: f32,
    pub kind: String,
}
#[derive(Clone, Debug, Deserialize, serde::Serialize)]
pub struct MeleeAttack {
    pub state: String,
    pub idle: String,
    pub death: String,
    pub event: String,
    pub reach: f32,
    pub lane_tolerance: f32,
    pub kind: String,
}
#[derive(Clone, Debug, Deserialize, serde::Serialize)]
pub struct Hitbox {
    pub offset: [f32; 2],
    pub half_size: [f32; 2],
}
impl Hitbox {
    pub fn apply(&self, game: &mut Game, id: ObjectId) -> Result<(), GameError> {
        game.set_collider(id, self.half_size[0], self.half_size[1], false)?;
        game.set_collider_offset(id, self.offset[0], self.offset[1])
    }
}
#[derive(Clone, Debug, Deserialize, serde::Serialize)]
pub struct DuelConfig {
    pub ranged: RangedAttack,
    pub melee: MeleeAttack,
    pub ranged_hitbox: Hitbox,
    pub melee_hitbox: Hitbox,
}
impl DuelConfig {
    pub fn from_toml(source: &str) -> Result<Self, GameError> {
        let config: Self = toml::from_str(source)
            .map_err(|e| GameError::InvalidContent(format!("combat TOML: {e}")))?;
        config.validate()?;
        Ok(config)
    }
    pub fn validate(&self) -> Result<(), GameError> {
        let r = &self.ranged;
        let m = &self.melee;
        let positive = [r.interval, r.range, r.speed, r.lifetime, m.reach];
        let nonnegative = [r.initial_delay, r.lane_tolerance, r.radius, m.lane_tolerance];
        let names = [&r.clip, &r.idle, &r.event, &r.socket, &r.kind,
            &m.state, &m.idle, &m.death, &m.event, &m.kind];
        if positive.iter().any(|x| !x.is_finite() || *x <= 0.)
            || nonnegative.iter().any(|x| !x.is_finite() || *x < 0.)
            || names.iter().any(|s| s.trim().is_empty())
            || [&self.ranged_hitbox, &self.melee_hitbox].iter().any(|h| {
                h.offset.iter().any(|v| !v.is_finite())
                    || h.half_size.iter().any(|v| !v.is_finite() || *v <= 0.)
            }) {
            return Err(GameError::InvalidContent("invalid animated combat settings".into()));
        }
        Ok(())
    }
}

#[derive(Default, Debug)]
pub struct CombatReport {
    pub projectiles: Vec<ObjectId>,
    pub bites: usize,
    pub missing_sockets: usize,
}

/// Per-actor scheduling state; shared profile data remains in the controller.
#[derive(serde::Serialize, serde::Deserialize)]
struct RangedActor {
    id: ObjectId,
    pending_shot: bool,
    shooting: bool,
    cooldown: f64,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct MeleeActor {
    id: ObjectId,
    target: Option<ObjectId>,
    dying: bool,
}

fn alive(game: &Game, id: ObjectId) -> bool {
    game.health(id).is_some_and(|hp| hp > 0.)
}

/// Check logical lane, faction, facing direction and authored distance tolerance.
fn distance_in_range(game: &Game, source: ObjectId, target: ObjectId,
    range: f32, tolerance: f32, direction: f32) -> Option<f32> {
    if source == target || !alive(game, source) || !alive(game, target)
        || game.combat_lane(source) != game.combat_lane(target)
        || !game.can_damage(source, target).unwrap_or(false) { return None; }
    let (a, b) = (game.position(source)?, game.position(target)?);
    let distance = (b.x - a.x) * direction;
    (distance >= 0. && distance <= range && (a.y - b.y).abs() <= tolerance)
        .then_some(distance)
}

/// Nearest opposing actor in front; stable ID tie break, regardless of insertion order.
fn nearest(game: &Game, source: ObjectId, candidates: impl Iterator<Item = ObjectId>,
    range: f32, tolerance: f32, direction: f32) -> Option<ObjectId> {
    candidates.filter_map(|id| {
        distance_in_range(game, source, id, range, tolerance, direction).map(|d| (d, id))
    }).min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.0.cmp(&b.1.0)))
      .map(|(_, id)| id)
}

/// One fixed-tick controller for all participants. All entities share a combat
/// profile for now; health, armor and animation players are independent in Game.
/// The host must own the animation-event stream and call this controller once per tick.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct AnimatedBattle {
    pub auto_shoot: bool,
    pub walking: bool,
    config: DuelConfig,
    ranged: Vec<RangedActor>,
    melee: Vec<MeleeActor>,
}
impl AnimatedBattle {
    pub fn new(config: DuelConfig) -> Result<Self, GameError> {
        config.validate()?;
        Ok(Self { auto_shoot: true, walking: true, config, ranged: Vec::new(),
            melee: Vec::new() })
    }
    fn check_actor(&self, game: &Game, id: ObjectId) -> Result<(), GameError> {
        if !alive(game, id) || game.animation_state(id).is_none() || game.animation_attack_owned(id)
            || self.ranged.iter().any(|a| a.id == id)
            || self.melee.iter().any(|a| a.id == id) {
            return Err(GameError::InvalidCommand("battle requires a new living animated actor".into()));
        }
        Ok(())
    }
    pub fn add_ranged(&mut self, game: &mut Game, id: ObjectId, lane: i32) -> Result<(), GameError> {
        self.check_actor(game, id)?;
        self.config.ranged_hitbox.apply(game, id)?;
        game.set_combat_lane(id, Some(lane))?;
        game.claim_animation_attack(id)?;
        self.ranged.push(RangedActor { id, pending_shot: false, shooting: false,
            cooldown: self.config.ranged.initial_delay as f64 });
        self.ranged.sort_by_key(|a| a.id.0);
        Ok(())
    }
    pub fn add_melee(&mut self, game: &mut Game, id: ObjectId, lane: i32) -> Result<(), GameError> {
        self.check_actor(game, id)?;
        if game.logical_animation_state(id).is_none() {
            return Err(GameError::InvalidCommand("melee actor needs an animation state controller".into()));
        }
        self.config.melee_hitbox.apply(game, id)?;
        game.set_combat_lane(id, Some(lane))?;
        game.claim_animation_attack(id)?;
        self.melee.push(MeleeActor { id, target: None, dying: false });
        self.melee.sort_by_key(|a| a.id.0);
        Ok(())
    }
    pub fn request_shot(&mut self, id: ObjectId) -> Result<(), GameError> {
        let actor = self.ranged.iter_mut().find(|a| a.id == id)
            .ok_or_else(|| GameError::InvalidCommand("unknown ranged participant".into()))?;
        actor.pending_shot = true;
        Ok(())
    }
    pub fn request_all_shots(&mut self) {
        for actor in &mut self.ranged { actor.pending_shot = true; }
    }
    pub fn melee_target(&self, id: ObjectId) -> Option<ObjectId> {
        self.melee.iter().find(|a| a.id == id).and_then(|a| a.target)
    }
    pub fn defeat_melee(&mut self, game: &mut Game, id: ObjectId) -> Result<(), GameError> {
        if self.melee.iter().any(|a| a.id == id) {
            if let Some(hp) = game.health(id).filter(|hp| *hp > 0.) {
                let mut api = GameApi::default();
                api.deal_damage(id, hp + game.armor(id).map_or(0., |a| a.current))?;
                game.apply(&mut api)?;
            }
        }
        Ok(())
    }
    fn handle_deaths(&mut self, game: &mut Game, remove_finished: bool) -> Result<(), GameError> {
        for actor in &self.ranged {
            if game.contains(actor.id) && !alive(game, actor.id) {
                // Ranged fixture has no death clip; remove instead of inventing one.
                game.despawn(actor.id)?;
            }
        }
        self.ranged.retain(|a| game.contains(a.id));
        for actor in &mut self.melee {
            if !game.contains(actor.id) || alive(game, actor.id) { continue; }
            if !actor.dying {
                actor.dying = true;
                actor.target = None;
                game.set_direction(actor.id, 0., 0.)?;
                game.set_animation_state(actor.id, &self.config.melee.death, false)?;
            } else if remove_finished && game.animation_state(actor.id)
                .is_some_and(|(_, playing, _, _)| !playing) {
                game.despawn(actor.id)?;
            }
        }
        self.melee.retain(|a| game.contains(a.id));
        Ok(())
    }
    /// Run all participants and the shared ECS exactly once. Like pre25,
    /// event-driven socket sampling assumes at most one PAM frame per tick.
    pub fn step(&mut self, game: &mut Game, atlas: &AtlasResolver,
        attachments: &AttachmentRegistry) -> Result<CombatReport, GameError> {
        if game.uses_project_adapter() {
            return Err(GameError::InvalidCommand("use the project adapter to advance this scene".into()));
        }
        let mut report = CombatReport::default();
        game.step_with_hooks(|game, phase| match phase {
            crate::core::TickPhase::Before(_) => self.prepare_tick(game),
            crate::core::TickPhase::After(_) => {
                report = self.finish_tick(game, atlas, attachments)?;
                Ok(())
            }
        })?;
        Ok(report)
    }
    pub(crate) fn prepare_tick(&mut self, game: &mut Game) -> Result<(), GameError> {
        self.handle_deaths(game, true)?;
        let m = &self.config.melee;
        let r = &self.config.ranged;
        for actor in &mut self.melee {
            if !alive(game, actor.id) { continue; }
            let target = nearest(game, actor.id, self.ranged.iter().map(|a| a.id),
                m.reach, m.lane_tolerance, -1.);
            if target.is_some() {
                game.set_direction(actor.id, 0., 0.)?;
                if target != actor.target {
                    game.set_animation_state(actor.id, &m.state, true)?;
                }
            } else {
                if actor.target.is_some() {
                    game.set_animation_state(actor.id, &m.idle, true)?;
                }
                game.set_direction(actor.id, if self.walking { -1. } else { 0. }, 0.)?;
            }
            actor.target = target;
        }
        for actor in &mut self.ranged {
            actor.cooldown = (actor.cooldown - game.tick_duration() as f64).max(0.);
            if !actor.shooting && (actor.pending_shot || (self.auto_shoot && actor.cooldown <= 0.))
                && nearest(game, actor.id, self.melee.iter().map(|a| a.id), r.range,
                    r.lane_tolerance, 1.).is_some() {
                game.play_animation(actor.id, &r.clip, false)?;
                actor.shooting = true;
                actor.pending_shot = false;
                actor.cooldown = r.interval as f64;
            }
        }
        Ok(())
    }
    pub(crate) fn finish_tick(&mut self, game: &mut Game, atlas: &AtlasResolver,
        attachments: &AttachmentRegistry) -> Result<CombatReport, GameError> {
        let mut report = CombatReport::default();
        let r = &self.config.ranged;
        let m = &self.config.melee;
        // Owned events are consumed once, in deterministic actor ID order.
        // Stable sorting preserves the order of multiple events from one actor.
        let mut events = game.take_animation_events_for(|id| self.has_ranged(id) || self.has_melee(id));
        events.sort_by_key(|event| event.object.0);
        for event in events {
            let id = event.object;
            if event.signal.name == r.event && self.ranged.iter().any(|a| a.id == id && a.shooting)
                && nearest(game, id, self.melee.iter().map(|a| a.id), r.range,
                    r.lane_tolerance, 1.).is_some() {
                let pos = game.position(id).expect("living ranged position");
                let definition = game.definition_id_of(id).unwrap_or("");
                let draw = game.draw_sprites(id).unwrap_or(&[]);
                if let Some([x, y]) = attachments.resolve(definition, &r.socket, draw, atlas, [pos.x, pos.y]) {
                    let damage = game.attack_damage(id).unwrap_or(0.);
                    let projectile = game.fire_projectile_from(id, WorldPosition { x, y },
                        (1., 0.), damage, r.speed, r.radius, r.lifetime, Some(r.kind.clone()))?;
                    report.projectiles.push(projectile);
                } else { report.missing_sockets += 1; }
            } else if event.signal.name == m.event {
                if let Some(target) = self.melee_target(id) {
                    if distance_in_range(game, id, target, m.reach, m.lane_tolerance, -1.).is_some() {
                        let damage = game.attack_damage(id).unwrap_or(0.);
                        if game.damage_from(id, target, damage, Some(m.kind.as_str()))? {
                            report.bites += 1;
                        }
                    }
                }
            }
        }
        for actor in &mut self.ranged {
            if actor.shooting && alive(game, actor.id) && game.animation_state(actor.id)
                .is_some_and(|(_, playing, _, _)| !playing) {
                game.play_animation(actor.id, &r.idle, true)?;
                actor.shooting = false;
            }
        }
        self.handle_deaths(game, false)?;
        Ok(report)
    }
    /// Keep fixed-tick backlog across rendering frames.
    pub fn advance(&mut self, game: &mut Game, elapsed: f64, max_steps: u32,
        atlas: &AtlasResolver, attachments: &AttachmentRegistry) -> Result<CombatReport, GameError> {
        let mut report = CombatReport::default();
        game.advance_with(elapsed, max_steps, |game| {
            let tick = self.step(game, atlas, attachments)?;
            report.projectiles.extend(tick.projectiles);
            report.bites += tick.bites;
            report.missing_sockets += tick.missing_sockets;
            Ok(())
        })?;
        Ok(report)
    }
}

/// Backward-compatible two-actor facade. Both examples now use the same runtime.
pub struct AnimatedDuel {
    pub ranged: ObjectId,
    pub melee: ObjectId,
    pub auto_shoot: bool,
    pub walking: bool,
    battle: AnimatedBattle,
}
impl AnimatedDuel {
    pub fn new(game: &mut Game, ranged: ObjectId, melee: ObjectId, config: DuelConfig)
        -> Result<Self, GameError> {
        if ranged == melee || !alive(game, ranged) || !alive(game, melee) {
            return Err(GameError::InvalidCommand("combat requires two distinct living actors".into()));
        }
        let mut battle = AnimatedBattle::new(config)?;
        battle.add_ranged(game, ranged, 0)?;
        battle.add_melee(game, melee, 0)?;
        Ok(Self { ranged, melee, auto_shoot: true, walking: true, battle })
    }
    pub fn request_shot(&mut self) { let _ = self.battle.request_shot(self.ranged); }
    pub fn eating(&self) -> bool { self.battle.melee_target(self.melee).is_some() }
    pub fn defeat_melee(&mut self, game: &mut Game) -> Result<(), GameError> {
        self.battle.defeat_melee(game, self.melee)
    }
    fn sync_controls(&mut self) {
        self.battle.auto_shoot = self.auto_shoot;
        self.battle.walking = self.walking;
    }
    pub fn step(&mut self, game: &mut Game, atlas: &AtlasResolver,
        attachments: &AttachmentRegistry) -> Result<CombatReport, GameError> {
        self.sync_controls();
        self.battle.step(game, atlas, attachments)
    }
    pub fn advance(&mut self, game: &mut Game, elapsed: f64, max_steps: u32,
        atlas: &AtlasResolver, attachments: &AttachmentRegistry) -> Result<CombatReport, GameError> {
        self.sync_controls();
        self.battle.advance(game, elapsed, max_steps, atlas, attachments)
    }
}

impl AnimatedBattle {
    /// Session validation is separate from simulation; don't replay registration
    /// because doing so would reset actor cooldowns and animation state.
    pub(crate) fn validate_checkpoint(&self, game: &Game) -> Result<(), GameError> {
        self.config.validate()?;
        let mut ids = std::collections::BTreeSet::new();
        let mut check = |id: ObjectId| ids.insert(id.0) && game.health(id).is_some()
            && game.animation_state(id).is_some() && game.combat_lane(id).is_some()
            && game.animation_attack_owned(id);
        if self.ranged.iter().any(|a| !check(a.id) || !a.cooldown.is_finite() || a.cooldown < 0.)
            || self.melee.iter().any(|a| !check(a.id) || game.logical_animation_state(a.id).is_none()) {
            return Err(GameError::InvalidContent("invalid animated battle checkpoint".into()));
        }
        Ok(())
    }
    /// Legacy session migration: attach exclusive attack ownership without
    /// resetting the scheduler or animation frames.
    pub(crate) fn migrate_attack_ownership(&self, game: &mut Game) -> Result<(), GameError> {
        for id in self.ranged.iter().map(|a| a.id).chain(self.melee.iter().map(|a| a.id)) {
            game.claim_animation_attack(id)?;
        }
        Ok(())
    }
    pub(crate) fn has_ranged(&self, id: ObjectId) -> bool { self.ranged.iter().any(|a| a.id == id) }
    pub(crate) fn has_melee(&self, id: ObjectId) -> bool { self.melee.iter().any(|a| a.id == id) }
}

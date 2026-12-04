//! Headless playable level: grid occupancy, sunlight, waves and win/loss.
//! Uses the existing fixed-tick timeline and AnimatedBattle, never Bevy UI.
use crate::{Game, GameError, GameTick, GridPosition, WorldPosition,
    api::ObjectId, animated_combat::AnimatedBattle, animation_catalog::AnimationCatalog,
    equipment::DamageAppearance, levels::{LevelSource, LevelTimeline, SpawnSource, WaveSource},
    visual::{AtlasResolver, AttachmentRegistry}};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct BoardGeometry {
    pub columns: i32,
    pub rows: i32,
    /// Top-left of the visible board, in top-down game coordinates.
    pub left: f32,
    pub top: f32,
    pub cell_width: f32,
    pub cell_height: f32,
    /// Shared PAM origin offset: alignment of the visible actor with a cell.
    pub origin_offset: [f32; 2],
    pub spawn_x: f32,
}
impl BoardGeometry {
    fn validate(&self) -> bool {
        (1..=64).contains(&self.columns) && (1..=64).contains(&self.rows)
            && [self.left, self.top, self.cell_width, self.cell_height,
                self.origin_offset[0], self.origin_offset[1], self.spawn_x].iter().all(|n| n.is_finite())
            && self.cell_width > 0. && self.cell_height > 0.
            && self.right().is_finite() && self.bottom().is_finite()
            && self.spawn_x >= self.right()
    }
    pub fn right(&self) -> f32 { self.left + self.columns as f32 * self.cell_width }
    pub fn bottom(&self) -> f32 { self.top + self.rows as f32 * self.cell_height }
    pub fn contains(&self, cell: GridPosition) -> bool {
        (0..self.columns).contains(&cell.column) && (0..self.rows).contains(&cell.row)
    }
    /// Right and bottom edges are exclusive; negative/NaN coordinates are rejected.
    pub fn cell_at(&self, x: f32, y: f32) -> Option<GridPosition> {
        if !x.is_finite() || !y.is_finite() || x < self.left || x >= self.right()
            || y < self.top || y >= self.bottom() { return None; }
        let cell = GridPosition { column: ((x-self.left)/self.cell_width).floor() as i32,
            row: ((y-self.top)/self.cell_height).floor() as i32 };
        self.contains(cell).then_some(cell)
    }
    pub fn center(&self, cell: GridPosition) -> Option<WorldPosition> {
        self.contains(cell).then(|| WorldPosition {
            x: self.left + (cell.column as f32 + 0.5)*self.cell_width,
            y: self.top + (cell.row as f32 + 0.5)*self.cell_height,
        })
    }
    pub fn plant_origin(&self, cell: GridPosition) -> Option<WorldPosition> {
        self.center(cell).map(|p| WorldPosition { x: p.x-self.origin_offset[0], y: p.y-self.origin_offset[1] })
    }
    fn spawn_origin(&self, lane: i32) -> Option<WorldPosition> {
        self.plant_origin(GridPosition { column: 0, row: lane }).map(|p| WorldPosition {
            x: self.spawn_x-self.origin_offset[0], y: p.y,
        })
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct SunConfig {
    pub initial: u32,
    pub plant_cost: u32,
    pub income: u32,
    pub interval_seconds: f64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct BoardWave {
    pub at_seconds: f64,
    pub spawns: Vec<LaneSpawn>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct LaneSpawn {
    pub definition: String,
    pub lane: i32,
    pub count: u32,
    pub interval_seconds: f64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct BoardConfig {
    pub id: String,
    pub plant_definition: String,
    pub zombie_definition: String,
    pub armored_definition: String,
    pub board: BoardGeometry,
    pub sun: SunConfig,
    pub waves: Vec<BoardWave>,
}
impl BoardConfig {
    pub fn from_toml(source: &str) -> Result<Self, GameError> {
        let config: Self = toml::from_str(source).map_err(|e| GameError::InvalidContent(e.to_string()))?;
        config.validate()?;
        Ok(config)
    }
    fn validate(&self) -> Result<(), GameError> {
        let names = [&self.plant_definition, &self.zombie_definition, &self.armored_definition];
        if self.id.trim().is_empty() || !self.board.validate() || self.sun.plant_cost == 0
            || !self.sun.interval_seconds.is_finite() || self.sun.interval_seconds <= 0.
            || names.iter().any(|n| n.trim().is_empty())
            || names[0] == names[1] || names[0] == names[2] || names[1] == names[2]
            || self.waves.is_empty() || self.waves.iter().any(|w| w.spawns.is_empty()) {
            return Err(GameError::InvalidContent("invalid board level settings".into()));
        }
        let mut total = 0u64;
        for wave in &self.waves {
            if !wave.at_seconds.is_finite() || wave.at_seconds < 0. {
                return Err(GameError::InvalidContent("invalid board wave time".into()));
            }
            for spawn in &wave.spawns {
                total += u64::from(spawn.count);
                if total > 10_000 || spawn.count == 0
                    || !spawn.interval_seconds.is_finite() || spawn.interval_seconds < 0.
                    || self.board.spawn_origin(spawn.lane).is_none()
                    || (spawn.definition != self.zombie_definition && spawn.definition != self.armored_definition) {
                    return Err(GameError::InvalidContent("invalid board wave participant or count".into()));
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelStatus { Running, Victory, Defeat }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlantResult { Planted(ObjectId), Outside, Occupied, NotEnoughSun, Finished }
#[derive(Default, Debug)]
pub struct LevelReport {
    pub zombies: Vec<ObjectId>,
    pub projectiles: Vec<ObjectId>,
    pub missing_sockets: usize,
}

pub struct BoardLevel {
    config: BoardConfig,
    timeline: LevelTimeline,
    cells: Vec<Option<ObjectId>>,
    zombies: Vec<ObjectId>,
    sun: u32,
    status: LevelStatus,
    tick_hz: u32,
    ticks: u64,
    income_ticks: u64,
    accumulator: f64,
}
impl BoardLevel {
    pub fn new(config: BoardConfig, game: &Game, catalog: &AnimationCatalog, tick: GameTick)
        -> Result<Self, GameError> {
        config.validate()?;
        if (game.tick_duration()-tick.seconds()).abs() > f32::EPSILON {
            return Err(GameError::InvalidContent("board and game tick mismatch".into()));
        }
        for definition in [&config.plant_definition, &config.zombie_definition, &config.armored_definition] {
            if game.definitions.key(definition).is_none() || !catalog.contains(definition) {
                return Err(GameError::InvalidContent(format!("missing board definition or animation: {definition}")));
            }
        }
        let mut waves = Vec::new();
        for wave in &config.waves {
            let spawns = wave.spawns.iter().map(|spawn| {
                let pos = config.board.spawn_origin(spawn.lane).expect("validated lane");
                SpawnSource { definition: spawn.definition.clone(), x: pos.x, y: pos.y,
                    count: spawn.count, interval_seconds: spawn.interval_seconds }
            }).collect();
            waves.push(WaveSource { at_seconds: wave.at_seconds, spawns });
        }
        let timeline = LevelTimeline::compile_source(LevelSource { id: config.id.clone(), waves }, &game.definitions, tick)?;
        let raw = (config.sun.interval_seconds * f64::from(tick.hertz())).ceil();
        if !raw.is_finite() || raw >= u64::MAX as f64 { return Err(GameError::InvalidContent("sun interval overflow".into())); }
        let income_ticks = (raw as u64).max(1);
        let cells = vec![None; (config.board.rows*config.board.columns) as usize];
        Ok(Self { sun: config.sun.initial, config, timeline, cells, zombies: Vec::new(),
            status: LevelStatus::Running, tick_hz: tick.hertz(), ticks: 0, income_ticks, accumulator: 0. })
    }
    pub fn geometry(&self) -> &BoardGeometry { &self.config.board }
    pub fn sun(&self) -> u32 { self.sun }
    pub fn plant_cost(&self) -> u32 { self.config.sun.plant_cost }
    pub fn status(&self) -> LevelStatus { self.status }
    pub fn pending(&self) -> usize { self.timeline.pending() }
    pub fn elapsed_seconds(&self) -> f64 { self.ticks as f64 / f64::from(self.tick_hz) }
    fn index(&self, cell: GridPosition) -> Option<usize> {
        self.geometry().contains(cell).then(|| (cell.row*self.geometry().columns+cell.column) as usize)
    }
    pub fn occupant(&self, cell: GridPosition, game: &Game) -> Option<ObjectId> {
        self.index(cell).and_then(|i| self.cells[i]).filter(|id| game.health(*id).is_some_and(|hp| hp > 0.))
    }
    /// All validation precedes spending. Roll back the spawned actor on setup failure.
    pub fn plant(&mut self, game: &mut Game, battle: &mut AnimatedBattle, catalog: &AnimationCatalog,
        cell: GridPosition) -> Result<PlantResult, GameError> {
        if self.status != LevelStatus::Running { return Ok(PlantResult::Finished); }
        let Some(i) = self.index(cell) else { return Ok(PlantResult::Outside); };
        if self.occupant(cell, game).is_some() { return Ok(PlantResult::Occupied); }
        if self.sun < self.plant_cost() { return Ok(PlantResult::NotEnoughSun); }
        let origin = self.geometry().plant_origin(cell).expect("validated cell");
        let id = game.spawn(&self.config.plant_definition, origin)?;
        if let Err(error) = catalog.attach(game, id, &self.config.plant_definition)
            .and_then(|_| battle.add_ranged(game, id, cell.row)) {
            game.despawn(id)?;
            return Err(error);
        }
        self.cells[i] = Some(id);
        self.sun -= self.plant_cost();
        Ok(PlantResult::Planted(id))
    }
    /// One simulation tick, independent of render FPS. First timeline tick is at t=1/hz.
    pub fn step(&mut self, game: &mut Game, battle: &mut AnimatedBattle, catalog: &AnimationCatalog,
        appearance: &DamageAppearance, atlas: &AtlasResolver, sockets: &AttachmentRegistry)
        -> Result<LevelReport, GameError> {
        let mut report = LevelReport::default();
        if self.status != LevelStatus::Running { return Ok(report); }
        for event in self.timeline.tick() {
            let definition = game.definitions.get(event.definition_key).ok_or_else(||
                GameError::InvalidContent("missing wave definition".into()))?.id.clone();
            let y = event.position.y + self.geometry().origin_offset[1];
            let lane = self.geometry().cell_at(self.geometry().left, y).ok_or_else(||
                GameError::InvalidContent("wave outside board".into()))?.row;
            let id = game.spawn(&definition, event.position)?;
            let setup = (|| {
                catalog.attach(game, id, &definition)?;
                if definition == self.config.armored_definition { appearance.equip(game, id)?; }
                appearance.sync(game, id)?;
                battle.add_melee(game, id, lane)?;
                Ok::<(), GameError>(())
            })();
            if let Err(error) = setup { game.despawn(id)?; return Err(error); }
            self.zombies.push(id);
            report.zombies.push(id);
        }
        let combat = battle.step(game, atlas, sockets)?;
        report.projectiles = combat.projectiles;
        report.missing_sockets = combat.missing_sockets;
        self.ticks += 1;
        if self.ticks % self.income_ticks == 0 { self.sun = self.sun.saturating_add(self.config.sun.income); }
        for cell in &mut self.cells {
            if cell.is_some_and(|id| !game.health(id).is_some_and(|hp| hp > 0.)) { *cell = None; }
        }
        self.zombies.retain(|id| game.contains(*id));
        // A living enemy's visible anchor crossing the left edge loses the level.
        if self.zombies.iter().any(|id| game.health(*id).is_some_and(|hp| hp > 0.) &&
            game.position(*id).is_some_and(|p| p.x+self.geometry().origin_offset[0] < self.geometry().left)) {
            self.status = LevelStatus::Defeat;
        } else if self.timeline.finished() && self.zombies.is_empty() {
            // Wait for the final death animation to finish before declaring victory.
            self.status = LevelStatus::Victory;
        }
        Ok(report)
    }
    pub fn advance(&mut self, game: &mut Game, battle: &mut AnimatedBattle, catalog: &AnimationCatalog,
        appearance: &DamageAppearance, atlas: &AtlasResolver, sockets: &AttachmentRegistry,
        elapsed: f64, max_steps: u32) -> Result<LevelReport, GameError> {
        let mut result = LevelReport::default();
        if self.status != LevelStatus::Running { return Ok(result); }
        if !elapsed.is_finite() || elapsed < 0. || !(self.accumulator+elapsed).is_finite() {
            return Err(GameError::InvalidCommand("invalid board delta".into()));
        }
        self.accumulator += elapsed;
        let dt = 1. / f64::from(self.tick_hz);
        for _ in 0..max_steps {
            if self.accumulator+1e-10 < dt || self.status != LevelStatus::Running { break; }
            let tick = self.step(game, battle, catalog, appearance, atlas, sockets)?;
            self.accumulator = (self.accumulator-dt).max(0.);
            result.zombies.extend(tick.zombies);
            result.projectiles.extend(tick.projectiles);
            result.missing_sockets += tick.missing_sockets;
        }
        Ok(result)
    }
}

//! Headless regression coverage for the first playable board, using real PAMs.
use pvz2_engine::{Game, GameTick, GridPosition,
    animated_combat::{AnimatedBattle, DuelConfig}, animation_catalog::AnimationCatalog,
    board_level::{BoardConfig, BoardLevel, LevelReport, LevelStatus, PlantResult},
    equipment::DamageAppearance, visual::{AtlasResolver, AttachmentRegistry}};
use std::path::Path;

fn config() -> BoardConfig {
    BoardConfig::from_toml(include_str!("../projects/pvz_demo/content/board_level_demo.toml")).unwrap()
}
struct Fixture {
    game: Game,
    battle: AnimatedBattle,
    catalog: AnimationCatalog,
    level: BoardLevel,
    appearance: DamageAppearance,
    atlas: AtlasResolver,
    sockets: AttachmentRegistry,
}
impl Fixture {
    fn new(config: BoardConfig) -> Self {
        let mut game = Game::new(GameTick::Hz30);
        for source in [include_str!("../projects/pvz_demo/content/peashooter.toml"),
            include_str!("../projects/pvz_demo/content/browncoat.toml"), include_str!("../projects/pvz_demo/content/conehead.toml")] {
            game.definitions.add_toml(source).unwrap();
        }
        let mut catalog = AnimationCatalog::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")),
            include_str!("../projects/pvz_demo/content/animations/original_combat.toml")).unwrap();
        catalog.alias("base:conehead", "base:browncoat").unwrap();
        let level = BoardLevel::new(config, &mut game, &catalog, GameTick::Hz30).unwrap();
        Self { game, catalog, level,
            battle: AnimatedBattle::new(DuelConfig::from_toml(include_str!("../projects/pvz_demo/content/animated_duel.toml")).unwrap()).unwrap(),
            appearance: DamageAppearance::from_toml(include_str!("../projects/pvz_demo/content/cone_damage.toml")).unwrap(),
            atlas: AtlasResolver::from_toml(include_str!("../projects/pvz_demo/content/atlas_manifest_exact.toml")).unwrap(),
            sockets: AttachmentRegistry::from_toml(include_str!("../projects/pvz_demo/content/animations/original_attachments.toml")).unwrap() }
    }
    fn plant(&mut self, column: i32, row: i32) -> PlantResult {
        self.level.plant(&mut self.game, &mut self.battle, &self.catalog, GridPosition { column, row }).unwrap()
    }
    fn step(&mut self) -> LevelReport {
        let report = self.level.step(&mut self.game, &mut self.battle, &self.catalog,
            &self.appearance, &self.atlas, &self.sockets).unwrap();
        assert_eq!(report.missing_sockets, 0);
        self.game.drain_events();
        report
    }
    fn advance(&mut self, dt: f64, max: u32) -> LevelReport {
        self.level.advance(&mut self.game, &mut self.battle, &self.catalog,
            &self.appearance, &self.atlas, &self.sockets, dt, max).unwrap()
    }
}
fn one_spawn() -> BoardConfig {
    let mut c = config();
    c.waves.truncate(1);
    c.waves[0].spawns.truncate(1);
    c.waves[0].at_seconds = 0.1;
    c.waves[0].spawns[0].lane = 0;
    c
}

#[test]
fn grid_edges_and_center_round_trip() {
    let g = config().board;
    assert_eq!(g.cell_at(g.left, g.top), Some(GridPosition { column: 0, row: 0 }));
    assert!(g.cell_at(g.right(), g.top).is_none());
    assert!(g.cell_at(g.left, g.bottom()).is_none());
    assert!(g.cell_at(f32::NAN, 100.).is_none());
    for row in 0..g.rows { for column in 0..g.columns {
        let cell = GridPosition { column, row };
        let p = g.center(cell).unwrap();
        assert_eq!(g.cell_at(p.x, p.y), Some(cell));
    } }
}
#[test]
fn placement_costs_sun_only_on_success_and_assigns_lane() {
    let mut f = Fixture::new(config());
    let PlantResult::Planted(id) = f.plant(0, 4) else { panic!("expected plant"); };
    assert_eq!(f.game.combat_lane(id), Some(4));
    assert_eq!(f.level.sun(&f.game), 200);
    assert_eq!(f.plant(0, 4), PlantResult::Occupied);
    assert_eq!(f.plant(-1, 4), PlantResult::Outside);
    assert_eq!(f.level.sun(&f.game), 200);
    assert!(matches!(f.plant(1, 4), PlantResult::Planted(_)));
    assert!(matches!(f.plant(2, 4), PlantResult::Planted(_)));
    assert_eq!(f.plant(3, 4), PlantResult::NotEnoughSun);
    assert_eq!(f.level.sun(&f.game), 0);
}
#[test]
fn income_is_fixed_tick_and_backlog_is_preserved() {
    let mut f = Fixture::new(config());
    f.advance(5., 100);
    assert_eq!(f.game.tick_index(), 100);
    assert_eq!(f.level.sun(&f.game), 300);
    f.advance(0., 50);
    assert_eq!(f.game.tick_index(), 150);
    assert_eq!(f.level.sun(&f.game), 325);
    assert_eq!(f.level.elapsed_seconds(&f.game), 5.);
}
#[test]
fn waves_spawn_on_exact_tick_with_original_animations_and_armor() {
    let mut c = one_spawn();
    c.waves[0].spawns[0].definition = "base:conehead".into();
    let mut f = Fixture::new(c);
    assert!(f.step().zombies.is_empty());
    assert!(f.step().zombies.is_empty());
    let r = f.step();
    assert_eq!(r.zombies.len(), 1);
    let id = r.zombies[0];
    assert_eq!(f.game.definition_id_of(id), Some("base:conehead"));
    assert_eq!(f.game.combat_lane(id), Some(0));
    assert_eq!(f.game.armor(id).unwrap().current, 370.);
    assert!(f.game.animation_state(id).is_some());
    assert_eq!(f.level.pending(&f.game), 0);
    assert_eq!(f.level.status(&f.game), LevelStatus::Running);
}
#[test]
fn destroyed_plant_releases_cell_without_refund() {
    let mut f = Fixture::new(config());
    let PlantResult::Planted(id) = f.plant(0, 0) else { panic!("expected plant"); };
    f.game.despawn(id).unwrap();
    f.step();
    assert_eq!(f.level.sun(&f.game), 200);
    assert!(matches!(f.plant(0, 0), PlantResult::Planted(_)));
    assert_eq!(f.level.sun(&f.game), 100);
}
#[test]
fn defeat_stops_level_and_rejects_planting() {
    let mut c = one_spawn();
    c.board.columns = 1;
    c.board.spawn_x = c.board.right();
    let mut f = Fixture::new(c);
    for _ in 0..200 {
        f.step();
        if f.level.status(&f.game) != LevelStatus::Running { break; }
    }
    assert_eq!(f.level.status(&f.game), LevelStatus::Defeat);
    let tick = f.game.tick_index();
    f.advance(1., 30);
    assert_eq!(f.game.tick_index(), tick);
    assert_eq!(f.plant(0, 0), PlantResult::Finished);
}
#[test]
fn victory_waits_for_last_death_animation_and_no_pending_spawns() {
    let mut f = Fixture::new(one_spawn());
    f.step(); f.step();
    let id = f.step().zombies[0];
    f.battle.defeat_melee(&mut f.game, id).unwrap();
    f.step();
    assert_eq!(f.level.status(&f.game), LevelStatus::Running);
    for _ in 0..300 {
        f.step();
        if f.level.status(&f.game) != LevelStatus::Running { break; }
    }
    assert_eq!(f.level.status(&f.game), LevelStatus::Victory);
    assert!(!f.game.contains(id));
}
#[test]
fn board_uses_real_combat_not_a_second_damage_system() {
    let mut f = Fixture::new(one_spawn());
    f.battle.walking = false;
    assert!(matches!(f.plant(4, 0), PlantResult::Planted(_)));
    f.step(); f.step();
    let zombie = f.step().zombies[0];
    let mut shots = 0;
    for _ in 0..150 { shots += f.step().projectiles.len(); }
    assert!(shots > 0);
    assert!(f.game.health(zombie).unwrap() < 190.);
}

#[test]
fn board_income_caps_and_restarts_with_new_level() {
    let mut c = config();
    c.sun.initial = u32::MAX - 10;
    let mut f = Fixture::new(c.clone());
    f.advance(5., 150);
    assert_eq!(f.level.sun(&f.game), u32::MAX);
    let fresh = Fixture::new(c);
    assert_eq!(fresh.level.sun(&fresh.game), u32::MAX - 10);
    assert_eq!(fresh.level.elapsed_seconds(&fresh.game), 0.);
}

#[test]
fn despawn_releases_cell_even_before_next_tick() {
    let mut f = Fixture::new(config());
    let PlantResult::Planted(old) = f.plant(0, 0) else { panic!("expected plant"); };
    f.game.despawn(old).unwrap();
    let cell = GridPosition { column: 0, row: 0 };
    assert_eq!(f.level.occupant(cell, &f.game), None);
    let PlantResult::Planted(new) = f.plant(0, 0) else { panic!("expected replacement"); };
    assert_ne!(old, new);
    assert_eq!(f.level.occupant(cell, &f.game), Some(new));
    assert_eq!(f.level.sun(&f.game), 100);
    f.step();
    assert_eq!(f.level.occupant(cell, &f.game), Some(new));
}

#[test]
fn failed_animation_setup_does_not_reserve_or_charge_cell() {
    let mut f = Fixture::new(config());
    let empty_catalog = AnimationCatalog::default();
    let cell = GridPosition { column: 0, row: 0 };
    assert!(f.level.plant(&mut f.game, &mut f.battle, &empty_catalog, cell).is_err());
    assert_eq!(f.level.sun(&f.game), 300);
    assert_eq!(f.level.occupant(cell, &f.game), None);
    assert!(matches!(f.plant(0, 0), PlantResult::Planted(_)));
    assert_eq!(f.level.sun(&f.game), 200);
}

#[test]
fn pause_stops_board_income_waves_and_planting() {
    let mut f = Fixture::new(config());
    f.advance(1., 30);
    let tick = f.game.tick_index();
    let pending = f.level.pending(&f.game);
    f.level.set_paused(&mut f.game, true).unwrap();
    assert_eq!(f.level.status(&f.game), LevelStatus::Paused);
    assert_eq!(f.plant(0, 0), PlantResult::Paused);
    f.advance(60., 1000);
    f.step();
    assert_eq!(f.game.tick_index(), tick);
    assert_eq!(f.level.pending(&f.game), pending);
    assert_eq!(f.level.sun(&f.game), 300);
    f.level.set_paused(&mut f.game, false).unwrap();
    f.advance(0., 1000);
    assert_eq!(f.game.tick_index(), tick);
    f.advance(4., 120);
    assert_eq!(f.level.sun(&f.game), 325);
}

#[test]
fn checkpoint_restores_playable_board_and_combat_schedule() {
    let mut f = Fixture::new(one_spawn());
    let PlantResult::Planted(plant) = f.plant(1,0) else { panic!("expected plant"); };
    for _ in 0..120 { f.step(); }
    let save = f.level.save_session(&f.game, &f.battle).unwrap();
    let (game, level, battle) = BoardLevel::restore_session(&save).unwrap();
    let mut restored = Fixture::new(one_spawn());
    restored.game = game; restored.level = level; restored.battle = battle;
    assert_eq!(f.level.sun(&f.game), restored.level.sun(&restored.game));
    assert_eq!(restored.level.occupant(GridPosition { column: 1, row: 0 }, &restored.game), Some(plant));
    for _ in 0..180 {
        let a = f.step(); let b = restored.step();
        assert_eq!(a.zombies,b.zombies);
        assert_eq!(a.projectiles,b.projectiles);
        assert_eq!(f.level.status(&f.game),restored.level.status(&restored.game));
        assert_eq!(f.level.sun(&f.game),restored.level.sun(&restored.game));
        assert_eq!(f.game.entity_count(),restored.game.entity_count());
        assert_eq!(f.game.animation_state(plant),restored.game.animation_state(plant));
        assert_eq!(f.game.health(plant),restored.game.health(plant));
    }
}

#[test]
fn board_uses_game_grid_and_migrates_pre36_session() {
    let mut f = Fixture::new(config());
    let PlantResult::Planted(id) = f.plant(0,0) else { panic!("expected plant"); };
    let cell = GridPosition { column: 0, row: 0 };
    assert_eq!(f.game.placement_grid().unwrap().occupant("plant",cell).unwrap(),Some(id));
    let save = f.level.save_session(&f.game,&f.battle).unwrap();
    let mut session: serde_json::Value = serde_json::from_str(&save).unwrap();
    assert_eq!(session["version"].as_u64(),Some(3));
    assert!(session["board"].get("placement").is_none());
    // Reconstruct the pre36 shape: grid in board, no grid field in Game.
    let mut core: serde_json::Value = serde_json::from_str(session["game"].as_str().unwrap()).unwrap();
    let placement = core.as_object_mut().unwrap().remove("placement").unwrap();
    // Move the v3 Game-owned scene, timeline and clock back to the old board shape.
    for (from, to) in [("scene", "scene"), ("timeline", "timeline"), ("accumulated_seconds", "accumulator")] {
        session["board"][to] = core[from].clone();
    }
    let default_game: serde_json::Value = serde_json::from_str(&Game::new(GameTick::Hz30).save_checkpoint().unwrap()).unwrap();
    core["scene"] = default_game["scene"].clone();
    core["timeline"] = serde_json::Value::Null;
    core.as_object_mut().unwrap().remove("project_adapter");
    core["accumulated_seconds"] = 0.into();
    for object in core["objects"].as_array_mut().unwrap() {
        object.as_object_mut().unwrap().remove("attack_driver");
    }
    core["version"] = 1.into();
    session["version"] = 1.into(); session["board"]["placement"] = placement;
    session["game"] = core.to_string().into();
    let (mut game, level, _) = BoardLevel::restore_session(&session.to_string()).unwrap();
    assert_eq!(level.occupant(cell,&game),Some(id));
    game.despawn(id).unwrap();
    assert_eq!(level.occupant(cell,&game),None);
}


#[test]
fn board_and_engine_share_clock_resources_and_status() {
    use pvz2_engine::scenes::SceneCommand;
    let mut f = Fixture::new(config());
    assert!(f.game.step().is_err()); // direct steps cannot bypass board setup
    f.advance(5., 150);
    assert_eq!(f.game.scene().ticks(), f.game.tick_index());
    assert_eq!(f.game.scene().resources().balance("sun").unwrap().amount, 325);
    assert_eq!(f.game.level_pending_spawns(), Some(f.level.pending(&f.game)));
    f.game.apply_scene_command(SceneCommand::CreditResource { key: "sun".into(), amount: 10 }).unwrap();
    assert_eq!(f.level.sun(&f.game), 335);
    f.game.apply_scene_command(SceneCommand::Pause(true)).unwrap();
    assert_eq!(f.level.status(&f.game), LevelStatus::Paused);
    let tick = f.game.tick_index();
    f.advance(10., 1000);
    assert_eq!(f.game.tick_index(), tick);
    f.level.set_paused(&mut f.game, false).unwrap();
    f.step();
    assert_eq!(f.game.scene().ticks(), tick + 1);
}

#[test]
fn board_session_v3_has_no_duplicate_runtime_and_restores_backlog() {
    let mut f = Fixture::new(config());
    f.advance(1., 5);
    let json = f.level.save_session(&f.game, &f.battle).unwrap();
    let doc: serde_json::Value = serde_json::from_str(&json).unwrap();
    for key in ["scene", "timeline", "accumulator", "placement"] {
        assert!(doc["board"].get(key).is_none(), "duplicate board field {key}");
    }
    let (game, level, battle) = BoardLevel::restore_session(&json).unwrap();
    let mut restored = Fixture::new(config());
    restored.game = game; restored.level = level; restored.battle = battle;
    f.advance(0., 30); restored.advance(0., 30);
    assert_eq!(f.game.tick_index(), 30);
    assert_eq!(f.game.tick_index(), restored.game.tick_index());
    assert_eq!(f.game.scene().ticks(), restored.game.scene().ticks());
}

#[test]
fn animation_owned_actor_cannot_also_use_automatic_weapon() {
    use pvz2_engine::combat::WeaponSpec;
    let mut f = Fixture::new(config());
    let PlantResult::Planted(id) = f.plant(0, 0) else { panic!("expected plant"); };
    let weapon = WeaponSpec { range: 1000., interval_seconds: 1., projectile_speed: 0.,
        projectile_radius: 0., projectile_lifetime: 0., damage_kind: None };
    assert!(f.game.configure_weapon(id, weapon.clone()).is_err());
    let save = f.level.save_session(&f.game, &f.battle).unwrap();
    let (mut game, _, _) = BoardLevel::restore_session(&save).unwrap();
    assert!(game.configure_weapon(id, weapon).is_err());
}

#[test]
fn board_terminal_rule_changes_the_game_scene_and_emits_event() {
    use pvz2_engine::foundation::GameEvent;
    let mut c = one_spawn();
    c.board.columns = 1;
    c.board.spawn_x = c.board.right();
    let mut f = Fixture::new(c);
    let mut observed = false;
    for _ in 0..1000 {
        f.level.step(&mut f.game, &mut f.battle, &f.catalog, &f.appearance, &f.atlas, &f.sockets).unwrap();
        observed |= f.game.drain_events().iter().any(|e| matches!(e,
            GameEvent::SceneStatusChanged { status: LevelStatus::Defeat, .. }));
        if f.game.scene().status().finished() { break; }
    }
    assert_eq!(f.game.scene().status(), LevelStatus::Defeat);
    assert!(observed);
}

#[test]
fn board_reports_scene_loaded_once_and_restore_does_not_repeat_it() {
    use pvz2_engine::foundation::GameEvent;
    let mut f = Fixture::new(config());
    let id = f.game.scene().id().to_owned();
    let events = f.game.drain_events();
    assert_eq!(events.iter().filter(|event| matches!(event,
        GameEvent::SceneLoaded { scene } if scene == &id)).count(), 1);
    let save = f.level.save_session(&f.game, &f.battle).unwrap();
    let (mut game, _, _) = BoardLevel::restore_session(&save).unwrap();
    assert!(!game.drain_events().iter().any(|event| matches!(event, GameEvent::SceneLoaded { .. })));
}

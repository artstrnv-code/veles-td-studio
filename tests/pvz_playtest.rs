//! Headless tests for the authored PvZ project and generic scene conditions.
use pvz2_engine::{Game, GameApi, GameTick, GridPosition, WorldPosition, LifecycleState,
    project::ProjectRuntime, scenes::SceneStatus};
use std::path::{Path, PathBuf};

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/pvz_playtest") }
fn damage(game: &mut Game, id: pvz2_engine::api::ObjectId, amount: f32) {
    let mut api = GameApi::default();
    api.deal_damage(id, amount).unwrap();
    game.apply(&mut api).unwrap();
}
fn neutral() -> Game {
    let mut game = Game::new_neutral(GameTick::Hz30);
    game.definitions.add_toml("id = 'raider'\nfaction = 'red'\n[stats]\nhp = 10.0\n").unwrap();
    game
}

#[test]
fn world_rules_wait_for_waves_and_dead_actors_when_requested() {
    let mut g = neutral();
    g.load_scene_toml(r#"
id = "test"
[[waves]]
at_seconds = 1.0
spawns = [{ definition = "raider", x = 20.0, y = 0.0 }]
[rules]
victory = [[{kind = "no_pending_spawns"}, {kind = "faction_count_at_most", faction = "red", count = 0, include_dead = true}]]
"#).unwrap();
    for _ in 0..29 { g.step().unwrap(); }
    assert_eq!(g.scene().status(), SceneStatus::Running);
    g.step().unwrap();
    assert_eq!(g.level_pending_spawns(), Some(0));
    let enemy = g.active_objects()[0];
    damage(&mut g, enemy, 100.);
    g.step().unwrap();
    assert_eq!(g.scene().status(), SceneStatus::Running);
    assert_eq!(g.lifecycle_state(enemy), LifecycleState::Dead);
    g.despawn(enemy).unwrap();
    g.step().unwrap();
    assert_eq!(g.scene().status(), SceneStatus::Victory);
}

#[test]
fn boundary_ignores_dead_actors_and_defeat_has_priority() {
    let scene = r#"
id = "test"
objects = [{definition = "raider", x = 0.0, y = 0.0}]
[rules]
victory = [[{kind = "no_pending_spawns"}]]
defeat = [[{kind = "faction_at_or_left_of", faction = "red", x = 0.0}]]
"#;
    let mut g = neutral();
    g.load_scene_toml(scene).unwrap();
    g.step().unwrap();
    assert_eq!(g.scene().status(), SceneStatus::Defeat);
    g.restart_scene().unwrap();
    let enemy = g.active_objects()[0];
    damage(&mut g, enemy, 100.);
    g.step().unwrap();
    assert_eq!(g.scene().status(), SceneStatus::Victory);
}

#[test]
fn both_authored_levels_load_and_offer_three_cards() {
    for (path, pending) in [("scenes/level_01.toml", 6), ("scenes/level_02.toml", 10)] {
        let mut r = ProjectRuntime::load_with_scene(root(), Some(Path::new(path)), false).unwrap();
        assert_eq!(r.game.level_pending_spawns(), Some(pending));
        assert!(r.entities.len() >= 29);
        let mut inventory = r.inventory().unwrap();
        for id in ["peashooter", "sunflower", "wallnut"] { inventory.toggle(id).unwrap(); }
        inventory.start().unwrap();
        let wall = inventory.place(&mut r.game, "wallnut", GridPosition {column: 2, row: 2}).unwrap();
        assert_eq!(r.game.health(wall), Some(600.));
        let sun = inventory.place(&mut r.game, "sunflower", GridPosition {column: 0, row: 0}).unwrap();
        assert_eq!(r.game.health(sun), Some(100.));
        let initial = r.game.scene().resources().balance("sun").unwrap().amount;
        for _ in 0..151 { r.step().unwrap(); }
        assert!(!r.game.object_snapshots().iter().any(|o| o.definition.as_deref() == Some("sun")), "sun must not appear before the production marker");
        for _ in 0..35 { r.step().unwrap(); }
        assert_eq!(r.game.scene().resources().balance("sun").unwrap().amount, initial);
        let collectible = r.game.object_snapshots().into_iter().find(|o| o.definition.as_deref() == Some("sun")).unwrap();
        let pos = collectible.position.unwrap();
        assert!(pvz2_engine::creator::input::click_at(&mut r.game, &r.lua, pos.x, pos.y, 16.).unwrap());
        assert_eq!(r.game.scene().resources().balance("sun").unwrap().amount, initial + 25);
    }
}

#[test]
fn conehead_uses_real_armor_not_extra_body_health() {
    let mut r = ProjectRuntime::load_with_scene(root(), None, false).unwrap();
    let id = r.game.spawn("conehead", WorldPosition { x: 100., y: 0. }).unwrap();
    r.step().unwrap();
    assert_eq!(r.game.armor(id).unwrap().current, 125.);
    assert_eq!(r.game.health(id), Some(75.));
    damage(&mut r.game, id, 50.);
    r.step().unwrap();
    assert_eq!(r.game.armor(id).unwrap().current, 75.);
    assert_eq!(r.game.health(id), Some(75.));
    assert_eq!(r.game.script_value(Some(id), "armor_stage:cone"), Some(&serde_json::json!(2)));
    damage(&mut r.game, id, 100.);
    r.step().unwrap();
    assert_eq!(r.game.armor(id).unwrap().current, 0.);
    assert_eq!(r.game.health(id), Some(50.));
    assert_eq!(r.game.script_value(Some(id), "armor_stage:cone"), Some(&serde_json::json!(0)));
}

#[test]
fn level_defeat_without_defenders() {
    let mut r = ProjectRuntime::load(root()).unwrap();
    // Disable one-shot lane defenses to isolate the boundary rule.
    for object in r.game.object_snapshots() {
        if object.definition.as_deref() == Some("lawnmower") { r.game.despawn(object.id).unwrap(); }
    }
    for _ in 0..2400 {
        if r.game.scene().status().finished() { break; }
        r.step().unwrap();
    }
    assert_eq!(r.game.scene().status(), SceneStatus::Defeat);
}

#[test]
fn final_wave_and_death_cleanup_allow_level_victory() {
    let mut r = ProjectRuntime::load(root()).unwrap();
    // Artificial damage isolates the victory/death rules from playtest balance.
    for _ in 0..900 {
        if r.game.scene().status().finished() { break; }
        r.step().unwrap();
        for object in r.game.object_snapshots() {
            if object.faction.as_deref() == Some("attackers") && object.lifecycle == LifecycleState::Active {
                damage(&mut r.game, object.id, 1500.);
            }
        }
        if r.game.level_pending_spawns().unwrap_or(0) > 0 {
            assert_eq!(r.game.scene().status(), SceneStatus::Running);
        }
    }
    assert_eq!(r.game.scene().status(), SceneStatus::Victory);
    assert!(!r.game.object_snapshots().iter().any(|o| o.faction.as_deref() == Some("attackers")));
}

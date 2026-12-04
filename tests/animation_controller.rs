use pvz2_engine::{Game, GameTick, WorldPosition, animation_catalog::AnimationCatalog};
use std::path::Path;

fn scene() -> (Game, pvz2_engine::api::ObjectId) {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo"));
    let catalog = AnimationCatalog::load(root,
        include_str!("../projects/pvz_demo/content/animations/zombie_fixture_catalog.toml")).unwrap();
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml")).unwrap();
    let zombie = catalog.spawn(&mut game, "base:browncoat", WorldPosition { x:300., y:100. }).unwrap();
    (game, zombie)
}
#[test]
fn zombie_auto_walk_then_idle() {
    let (mut game, zombie) = scene();
    assert_eq!(game.logical_animation_state(zombie), Some("idle"));
    game.set_direction(zombie, -1., 0.).unwrap();
    game.step().unwrap();
    assert_eq!(game.logical_animation_state(zombie), Some("walk"));
    game.set_direction(zombie, 0., 0.).unwrap();
    game.step().unwrap();
    assert_eq!(game.logical_animation_state(zombie), Some("idle"));
}
#[test]
fn one_shot_action_resumes_walk() {
    let (mut game, zombie) = scene();
    game.set_direction(zombie, -1., 0.).unwrap();
    game.step().unwrap();
    game.set_animation_state(zombie, "attack", false).unwrap();
    for _ in 0..30 { game.step().unwrap(); }
    assert_eq!(game.logical_animation_state(zombie), Some("walk"));
}
#[test]
fn unknown_state_does_not_change_state() {
    let (mut game, zombie) = scene();
    assert!(game.set_animation_state(zombie, "nonexistent", false).is_err());
    assert_eq!(game.logical_animation_state(zombie), Some("idle"));
}
#[test]
fn independent_zombie_animation_states() {
    let (mut game, first) = scene();
    let asset = std::sync::Arc::new(pvz2_engine::pam_import::import_pam_json(
        include_str!("../projects/pvz_demo/content/animations/zombie_fixture.pam.json")).unwrap());
    let second = game.spawn("base:browncoat", WorldPosition { x:500., y:100. }).unwrap();
    game.attach_animation(second, asset).unwrap();
    let binds = ["idle","walk","attack","death"].map(|s|(s.into(),s.into()));
    game.attach_animation_controller(second, &binds).unwrap();
    game.set_direction(first, 0., 0.).unwrap();
    game.set_direction(second, -1., 0.).unwrap();
    game.step().unwrap();
    assert_eq!(game.logical_animation_state(first), Some("idle"));
    assert_eq!(game.logical_animation_state(second), Some("walk"));
}

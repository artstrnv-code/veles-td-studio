//! Headless regression coverage for the same components used by Creator Preview.
use pvz2_engine::{project::ProjectRuntime, WorldPosition, LifecycleState, GameApi};
use std::path::{Path, PathBuf};
fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/creator_demo") }
fn isolated() -> ProjectRuntime { ProjectRuntime::load_with_scene(root(), None, false).unwrap() }
fn point(x: f32, y: f32) -> WorldPosition { WorldPosition { x, y } }

#[test]
fn ranged_attack_waits_for_pam_marker() {
    let mut r = isolated();
    let plant = r.game.spawn("shooter", point(0., 0.)).unwrap();
    let _zombie = r.game.spawn("walker", point(120., 0.)).unwrap();
    r.step().unwrap();
    assert_eq!(r.game.logical_animation_state(plant), Some("attack"));
    for _ in 0..15 { r.step().unwrap(); }
    assert_eq!(r.game.runtime_snapshot().projectiles, 0);
    // attack begins at 31; use_action is authored at 47.
    r.step().unwrap();
    assert_eq!(r.game.runtime_snapshot().projectiles, 1);
}

#[test]
fn lethal_damage_plays_terminal_clip_and_despawns() {
    let mut r = isolated();
    let plant = r.game.spawn("shooter", point(0., 0.)).unwrap();
    let zombie = r.game.spawn("walker", point(120., 0.)).unwrap();
    r.step().unwrap();
    assert!(r.game.damage_from(plant, zombie, 1500., None).unwrap());
    assert_eq!(r.game.lifecycle_state(zombie), LifecycleState::Dead);
    r.step().unwrap();
    assert_eq!(r.game.logical_animation_state(zombie), Some("death"));
    assert!(r.game.contains(zombie));
    for _ in 0..20 { r.step().unwrap(); }
    assert!(r.game.contains(zombie));
    for _ in 0..45 { r.step().unwrap(); }
    assert!(!r.game.contains(zombie));
}

#[test]
fn melee_damage_is_marker_driven_and_movement_stops() {
    let mut r = isolated();
    let plant = r.preview_entity(Path::new("entities/producer.toml")).unwrap();
    let zombie = r.game.spawn("walker", point(20., 0.)).unwrap();
    r.step().unwrap();
    assert_eq!(r.game.logical_animation_state(zombie), Some("attack"));
    let pos = r.game.position(zombie).unwrap();
    for _ in 0..35 { r.step().unwrap(); }
    assert_eq!(r.game.position(zombie).unwrap().x, pos.x);
    assert_eq!(r.game.health(plant), Some(100.));
    r.step().unwrap(); // first bite at 189, attack starts at 153
    assert_eq!(r.game.health(plant), Some(90.));
}

#[test]
fn unanimated_death_despawns_and_animated_death_works_in_diagnostic_mode() {
    let mut r = isolated();
    let plant = r.preview_entity(Path::new("entities/producer.toml")).unwrap();
    let zombie = r.game.spawn("walker", point(120., 0.)).unwrap();
    assert!(r.step_diagnostic().unwrap().is_empty());
    let mut api = GameApi::default();
    api.deal_damage(plant, 1500.).unwrap();
    api.deal_damage(zombie, 1500.).unwrap();
    r.game.apply(&mut api).unwrap();
    assert!(r.step_diagnostic().unwrap().is_empty());
    assert!(!r.game.contains(plant));
    assert_eq!(r.game.logical_animation_state(zombie), Some("death"));
    for _ in 0..65 { assert!(r.step_diagnostic().unwrap().is_empty()); }
    assert!(!r.game.contains(zombie));
}

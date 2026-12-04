//! Project-level PAM presentation and isolated preview regressions; no GPU required.
use pvz2_engine::{creator::EntityDocument, project::ProjectRuntime, GridPosition, WorldPosition};
use std::path::{Path, PathBuf};
fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/creator_demo") }

#[test]
fn isolated_income_has_entry_resource_context_but_no_level_objects() {
    let mut runtime = ProjectRuntime::load_with_scene(root(), None, false).unwrap();
    runtime.preview_component(Path::new("components/income.lua")).unwrap();
    assert_eq!(runtime.game.scene().id(), "default");
    assert_eq!(runtime.game.active_objects().len(), 1);
    assert!(runtime.game.placement_grid().is_none());
    assert!(runtime.inventory().unwrap().selected().is_empty());
    assert_eq!(runtime.game.scene().resources().balance("sun").unwrap().amount, 300);
    for _ in 0..90 { runtime.step().unwrap(); }
    assert_eq!(runtime.game.scene().resources().balance("sun").unwrap().amount, 325);
    assert_eq!(runtime.game.active_objects().len(), 1);
}

#[test]
fn isolated_entity_has_animation_and_resource_context() {
    let mut runtime = ProjectRuntime::load_with_scene(root(), None, false).unwrap();
    let id = runtime.preview_entity(Path::new("entities/shooter.toml")).unwrap();
    let atlas = runtime.atlas.as_ref().unwrap();
    let parts = runtime.game.draw_sprites(id).unwrap();
    assert!(!parts.is_empty());
    assert!(parts.iter().all(|part| atlas.resolve(&part.resource_id).is_some()));
    assert!(runtime.game.animation_state(id).is_some());
    runtime.step().unwrap();
    assert!(!runtime.game.draw_sprites(id).unwrap().is_empty());
    assert_eq!(runtime.game.scene().resources().balance("sun").unwrap().amount, 300);
}

#[test]
fn inventory_and_wave_spawns_receive_animations_without_special_game_code() {
    let mut runtime = ProjectRuntime::load(root()).unwrap();
    let mut inventory = runtime.inventory().unwrap();
    inventory.toggle("producer").unwrap(); inventory.toggle("shooter").unwrap(); inventory.start().unwrap();
    let shooter = inventory.place(&mut runtime.game, "shooter", GridPosition { column: 0, row: 0 }).unwrap();
    assert!(!runtime.game.draw_sprites(shooter).unwrap().is_empty());
    assert_eq!(runtime.game.scene().resources().balance("sun").unwrap().amount, 200);
    for _ in 0..160 { runtime.step().unwrap(); }
    let walker = runtime.game.object_snapshots().into_iter().find(|o|o.definition.as_deref()==Some("walker")).unwrap();
    assert!(!runtime.game.draw_sprites(walker.id).unwrap().is_empty());
    assert_eq!(runtime.game.logical_animation_state(walker.id), Some("walk"));
}

#[test]
fn scene_restart_and_in_place_checkpoint_restore_preserve_spawn_catalog() {
    let mut runtime = ProjectRuntime::load(root()).unwrap();
    let before = runtime.game.save_checkpoint().unwrap();
    runtime.game.restart_scene().unwrap();
    let id = runtime.game.spawn("shooter", WorldPosition {x: 32.,y: 32.}).unwrap();
    assert!(runtime.game.animation_state(id).is_some());
    runtime.game.restore_checkpoint(&before).unwrap();
    let id = runtime.game.spawn("shooter", WorldPosition {x: 32.,y: 32.}).unwrap();
    assert!(runtime.game.animation_state(id).is_some());
    let plain = runtime.game.spawn("producer", WorldPosition {x: 96.,y: 32.}).unwrap();
    assert!(runtime.game.animation_state(plain).is_none());
}

#[test]
fn visual_scale_is_optional_and_must_be_positive() {
    let base = pvz2_engine::creator::DocumentKind::Entity.template("actor");
    let plain = EntityDocument::parse(&base).unwrap();
    assert_eq!(plain.visual_scale,1.0);
    assert_eq!(plain.visual_origin,[0.0,0.0]);
    assert!(EntityDocument::parse(&(base.clone()+"\n[visual]\nscale = 0.0\n")).is_err());
    let sprite = EntityDocument::parse(&(base+"\n[visual]\nscale = 0.5\norigin = [20.0, 30.0]\n")).unwrap();
    assert_eq!(sprite.visual_scale,0.5);
    assert_eq!(sprite.visual_origin,[20.0,30.0]);
}

//! The sunflower uses the same catalog, Lua behavior and placement as other entities.
use pvz2_engine::{project::ProjectRuntime};
use std::path::Path;

#[test]
fn sunflower_animation_and_production_use_existing_runtime() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/pvz_playtest");
    let mut r = ProjectRuntime::load_with_scene(root, None, false).unwrap();
    let id = r.preview_entity(Path::new("entities/sunflower.toml")).unwrap();
    assert_eq!(r.game.logical_animation_state(id), Some("idle"));
    let parts = r.game.draw_sprites(id).unwrap();
    assert_eq!(parts.len(), 2);
    assert!(parts.iter().all(|p| r.atlas.as_ref().unwrap().resolve(&p.resource_id).is_some()));
    let initial = r.game.scene().resources().balance("sun").unwrap().amount;
    for _ in 0..151 { r.step().unwrap(); }
    assert_eq!(r.game.logical_animation_state(id), Some("produce"));
    assert!(r.game.object_snapshots().iter().any(|o| o.definition.as_deref() == Some("sun") && o.position.is_some_and(|p| p.x == 16. && p.y == -16.)));
    assert_eq!(r.game.scene().resources().balance("sun").unwrap().amount, initial);
    for _ in 0..35 { r.step().unwrap(); }
    assert_eq!(r.game.logical_animation_state(id), Some("idle"));
}

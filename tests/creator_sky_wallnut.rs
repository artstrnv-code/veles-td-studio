//! Runtime regressions for the authored playtest, using no GUI or GPU.
use pvz2_engine::{GameApi, WorldPosition, creator::{EntityDocument, input::click_at}, project::ProjectRuntime};
use std::path::Path;
fn root() -> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_playtest")) }

#[test]
fn wallnut_uses_three_visual_states_and_unchanged_health() {
    let mut r = ProjectRuntime::load_with_scene(root(), None, false).unwrap();
    let id = r.game.spawn("wallnut", WorldPosition { x: 32., y: 32. }).unwrap();
    r.step().unwrap();
    assert_eq!(r.game.health(id), Some(600.));
    for (damage, state) in [(0., "idle"), (220., "damaged"), (200., "critical")] {
        if damage > 0. { let mut api = GameApi::default(); api.deal_damage(id, damage).unwrap(); r.game.apply(&mut api).unwrap(); }
        r.step().unwrap();
        assert_eq!(r.game.logical_animation_state(id), Some(state));
        let sprites = r.game.draw_sprites(id).unwrap();
        assert_eq!(sprites.len(), 1);
        assert_eq!(sprites[0].resource_id, format!("veles_temp_wallnut_{state}"));
        assert!(r.atlas.as_ref().unwrap().resolve(&sprites[0].resource_id).is_some());
    }
}

#[test]
fn sky_sun_falls_stops_and_can_be_collected_without_adding_waves() {
    let mut r = ProjectRuntime::load(root()).unwrap();
    let before = r.game.scene().resources().balance("sun").unwrap().amount;
    assert!(!r.entities["sky_spawner"].visual_visible);
    for _ in 0..179 { r.step().unwrap(); }
    assert!(!r.game.object_snapshots().iter().any(|o| o.definition.as_deref()==Some("sky_sun")));
    for _ in 0..4 { r.step().unwrap(); }
    let id = r.game.object_snapshots().into_iter().find(|o| o.definition.as_deref()==Some("sky_sun")).unwrap().id;
    let start = r.game.position(id).unwrap().y;
    for _ in 0..120 { r.step().unwrap(); }
    let p = r.game.position(id).unwrap();
    assert!(p.y > start && p.y < 320.);
    assert_eq!(r.game.script_value(Some(id), "fall_landed"), Some(&serde_json::json!(true)));
    for _ in 0..10 { r.step().unwrap(); }
    assert_eq!(r.game.position(id).unwrap().y, p.y);
    assert_eq!(r.game.scene().resources().balance("sun").unwrap().amount, before);
    assert!(click_at(&mut r.game, &r.lua, p.x, p.y, 16.).unwrap());
    assert_eq!(r.game.scene().resources().balance("sun").unwrap().amount, before+25);
    assert!(!r.game.contains(id));
    assert_eq!(r.game.level_pending_spawns(), Some(5));
}

#[test]
fn invisible_entities_are_opt_in() {
    let old = EntityDocument::parse("[metadata]\nid='test'\n[stats]\nhp=1.0\n").unwrap();
    let hidden = EntityDocument::parse("[metadata]\nid='test'\n[stats]\nhp=1.0\n[visual]\nvisible=false\n").unwrap();
    assert!(old.visual_visible);
    assert!(!hidden.visual_visible);
}

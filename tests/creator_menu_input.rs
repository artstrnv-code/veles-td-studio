//! Regression coverage for menu presentation and pointer-only hit areas.
use pvz2_engine::{creator::{EntityDocument, MenuView, SceneDocument, input::{click_at, click_at_with_radius}, scene_edit::{SceneDraft, validate_scene_draft}}, project::ProjectRuntime, WorldPosition};
use std::path::Path;
const LEVEL: &str = include_str!("../projects/pvz_playtest/scenes/level_01.toml");
fn root() -> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_playtest")) }

#[test]
fn menu_round_trip_and_validation() {
    let mut draft = SceneDraft::parse(LEVEL).unwrap();
    draft.document.menu.choose_title = "Select defenders".into();
    draft.document.menu.background = Some("assets/textures/modern_day.png".into());
    draft.document.menu.button_width = 220.;
    let text = draft.to_toml().unwrap();
    assert_eq!(SceneDocument::parse(&text).unwrap().menu, draft.document.menu);
    let before: toml::Table = toml::from_str(LEVEL).unwrap();
    let after: toml::Table = toml::from_str(&text).unwrap();
    for key in ["placement", "objects", "waves", "rules", "resources"] {
        assert_eq!(before.get(key), after.get(key), "{key}");
    }
    validate_scene_draft(root(), &text).unwrap();
    draft.document.menu.background = Some("assets/missing.png".into());
    assert!(validate_scene_draft(root(), &draft.to_toml().unwrap()).is_err());
    draft.document.menu.title_size = 0.;
    assert!(draft.to_toml().is_err());
}
#[test]
fn legacy_scene_and_pointer_defaults() {
    assert_eq!(SceneDocument::parse("id = 'legacy'").unwrap().menu, MenuView::default());
    let src = "[metadata]\nid = 'test'\n[stats]\nhp = 1.0\n";
    assert_eq!(EntityDocument::parse(src).unwrap().click_radius, None);
    assert!(EntityDocument::parse(&format!("{src}\n[visual]\nclick_radius = -1.0\n")).is_err());
}
#[test]
fn larger_sun_hit_area_keeps_nearest_target_and_single_credit() {
    let mut r = ProjectRuntime::load(root()).unwrap();
    let a = r.game.spawn("sun", WorldPosition { x: 100., y: 100. }).unwrap();
    let b = r.game.spawn("sun", WorldPosition { x: 180., y: 100. }).unwrap();
    r.step().unwrap();
    let before = r.game.scene().resources().balance("sun").unwrap().amount;
    assert!(!click_at(&mut r.game, &r.lua, 138., 100., 15.).unwrap());
    let entities = &r.entities;
    assert_eq!(entities["sun"].click_radius, Some(52.));
    assert!(click_at_with_radius(&mut r.game, &r.lua, 138., 100., 15., |id| entities.get(id).and_then(|e| e.click_radius)).unwrap());
    assert!(!r.game.contains(a));
    assert!(r.game.contains(b));
    assert_eq!(r.game.scene().resources().balance("sun").unwrap().amount, before+25);
    assert!(!click_at_with_radius(&mut r.game, &r.lua, 100., 100., 15., |id| entities.get(id).and_then(|e| e.click_radius)).unwrap());
    assert_eq!(r.game.scene().resources().balance("sun").unwrap().amount, before+25);
}

//! Presentation configuration is independent of simulation and survives the scene form.
use pvz2_engine::{creator::{SceneDocument, InventoryDock, scene_edit::{SceneDraft, validate_scene_draft}}, project::ProjectRuntime, GridPosition};
use std::path::Path;
const LEVEL: &str = include_str!("../projects/pvz_playtest/scenes/level_01.toml");
fn root() -> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_playtest")) }

#[test]
fn style_round_trips_without_overwriting_rules() {
    let mut draft = SceneDraft::parse(LEVEL).unwrap();
    assert_eq!(draft.document.inventory.view.dock, InventoryDock::Top);
    draft.document.inventory.view.dock = InventoryDock::Bottom;
    draft.document.inventory.view.card_width = 130.;
    draft.document.inventory.view.card_background = Some("assets/textures/pea.png".into());
    draft.document.inventory.view.show_cost = false;
    draft.document.projectile_visual.radius = 3.;
    let text = draft.to_toml().unwrap();
    let doc = SceneDocument::parse(&text).unwrap();
    assert_eq!(doc.inventory.view, draft.document.inventory.view);
    assert_eq!(doc.projectile_visual, draft.document.projectile_visual);
    let old: toml::Table = toml::from_str(LEVEL).unwrap();
    let new: toml::Table = toml::from_str(&text).unwrap();
    assert_eq!(old.get("rules"), new.get("rules"));
    assert_eq!(old.get("waves"), new.get("waves"));
    validate_scene_draft(root(), &text).unwrap();
}
#[test]
fn style_validates_dimensions_and_asset_paths() {
    let mut draft = SceneDraft::parse(LEVEL).unwrap();
    draft.document.inventory.view.card_height = 0.;
    assert!(draft.to_toml().is_err());
    draft.document.inventory.view.card_height = 96.;
    draft.document.projectile_visual.radius = f32::NAN;
    assert!(draft.to_toml().is_err());
    draft.document.projectile_visual.radius = 4.;
    draft.document.inventory.view.shovel_icon = Some("assets/missing.png".into());
    assert!(validate_scene_draft(root(), &draft.to_toml().unwrap()).is_err());
    draft.document.inventory.view.shovel_icon = None;
    draft.document.projectile_visual.texture = Some("assets/missing.png".into());
    assert!(validate_scene_draft(root(), &draft.to_toml().unwrap()).is_err());
}
#[test]
fn old_scenes_use_defaults() {
    let doc = SceneDocument::parse("id = 'legacy'").unwrap();
    assert!(doc.inventory.view.is_default());
    assert_eq!(doc.projectile_visual.radius, 4.);
    assert!(doc.projectile_visual.texture.is_none());
    let draft = SceneDraft::parse("id = 'legacy'").unwrap();
    let table: toml::Table = toml::from_str(&draft.to_toml().unwrap()).unwrap();
    assert!(!table.contains_key("visual"));
    assert!(!table.contains_key("inventory"));
}
#[test]
fn appearance_does_not_change_purchase_or_cooldown() {
    let mut runtime = ProjectRuntime::load(root()).unwrap();
    let mut inventory = runtime.inventory().unwrap();
    inventory.config.view.show_cost = false;
    inventory.config.view.show_cooldown = false;
    for id in ["peashooter", "sunflower", "wallnut"] { inventory.toggle(id).unwrap(); }
    inventory.start().unwrap();
    inventory.place(&mut runtime.game, "peashooter", GridPosition{column:2,row:2}).unwrap();
    assert_eq!(runtime.game.scene().resources().balance("sun").unwrap().amount, 200);
    assert_eq!(inventory.remaining("peashooter", &runtime.game), 150);
    assert!(inventory.place(&mut runtime.game, "peashooter", GridPosition{column:3,row:2}).is_err());
}

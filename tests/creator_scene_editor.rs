//! Scene form regression tests: run without the optional desktop UI.
use pvz2_engine::creator::{SceneKind, SceneDocument, scene_edit::{SceneDraft, GridDraft, validate_scene_draft}};
use pvz2_engine::levels::{WaveSource, SpawnSource};
use std::path::Path;

fn root() -> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/creator_demo")) }
const LEVEL: &str = include_str!("../projects/creator_demo/scenes/first_level.toml");

#[test]
fn scene_form_preserves_unedited_rules_and_round_trips() {
    let mut draft = SceneDraft::parse(LEVEL).unwrap();
    draft.document.name = "New test level".into();
    draft.document.kind = SceneKind::Map;
    draft.grid.as_mut().unwrap().columns = 12;
    draft.document.source.resources.get_mut("sun").unwrap().initial = 450;
    draft.document.inventory.entities.reverse();
    let out = draft.to_toml().unwrap();
    let parsed = SceneDocument::parse(&out).unwrap();
    assert_eq!(parsed.kind, SceneKind::Map);
    assert_eq!(parsed.name, "New test level");
    assert_eq!(parsed.source.placement.unwrap().layout.columns(), 12);
    assert_eq!(parsed.source.resources["sun"].initial, 450);
    assert_eq!(parsed.inventory.entities, vec!["shooter", "producer"]);
    let old: toml::Table = toml::from_str(LEVEL).unwrap();
    let new: toml::Table = toml::from_str(&out).unwrap();
    assert_eq!(old.get("rules"), new.get("rules"));
    validate_scene_draft(root(), &out).unwrap();
}

#[test]
fn wave_form_uses_existing_scheduler_validation() {
    let mut draft = SceneDraft::parse(LEVEL).unwrap();
    draft.document.source.waves.push(WaveSource { at_seconds: 12.0, spawns: vec![SpawnSource { definition: "walker".into(), x: 544., y: 96., count: 2, interval_seconds: 1.5, delay_seconds: 0. }] });
    let out = draft.to_toml().unwrap();
    let doc = SceneDocument::parse(&out).unwrap();
    assert_eq!(doc.source.waves[1].spawns[0].count, 2);
    assert_eq!(doc.source.waves[1].spawns[0].interval_seconds, 1.5);
    validate_scene_draft(root(), &out).unwrap();
    draft.document.source.waves[1].spawns[0].definition = "missing_definition".into();
    assert!(validate_scene_draft(root(), &draft.to_toml().unwrap()).is_err());
    draft.document.source.waves[1].spawns[0].definition = "walker".into();
    draft.document.source.waves[1].spawns[0].count = 0;
    assert!(validate_scene_draft(root(), &draft.to_toml().unwrap()).is_err());
}

#[test]
fn scene_form_rejects_invalid_grid_and_inventory() {
    let mut draft = SceneDraft::parse(LEVEL).unwrap();
    draft.grid.as_mut().unwrap().cell_width = 0.;
    assert!(draft.to_toml().is_err());
    draft.grid = Some(GridDraft::default());
    draft.document.inventory.slots = Some(10);
    assert!(draft.to_toml().is_err());
    draft.document.inventory.slots = Some(2);
    draft.document.inventory.layer = "nonexistent".into();
    assert!(validate_scene_draft(root(), &draft.to_toml().unwrap()).is_err());
}

#[test]
fn empty_scene_and_legacy_scene_keep_optional_sections_optional() {
    let draft = SceneDraft::parse("id = 'legacy'\n[flags]\nready = true\n[timers.clock]\nseconds = 2.0\nrepeat = true\n").unwrap();
    let out = draft.to_toml().unwrap();
    let doc = SceneDocument::parse(&out).unwrap();
    assert_eq!(doc.source.id, "legacy");
    assert_eq!(doc.source.flags.get("ready"), Some(&true));
    assert!(doc.source.timers["clock"].repeat);
    assert!(doc.source.placement.is_none());
    assert!(doc.inventory.entities.is_empty());
    assert!(doc.background.is_none());
    let mut draft = SceneDraft::parse(LEVEL).unwrap();
    draft.document.inventory.slots = None;
    assert!(SceneDocument::parse(&draft.to_toml().unwrap()).unwrap().inventory.slots.is_none());
}

#[test]
fn project_validation_checks_resources_and_background() {
    let mut draft = SceneDraft::parse(LEVEL).unwrap();
    draft.document.source.resources.get_mut("sun").unwrap().initial = 10_000;
    assert!(validate_scene_draft(root(), &draft.to_toml().unwrap()).is_err());
    draft.document.source.resources.get_mut("sun").unwrap().initial = 300;
    draft.document.background = Some("assets/textures/no-such-file.png".into());
    assert!(validate_scene_draft(root(), &draft.to_toml().unwrap()).is_err());
}

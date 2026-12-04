//! Headless verification of the new authoring pipeline; no GUI required.
use pvz2_engine::{creator::{self, DocumentKind, EntityDocument, SceneDocument}, project::ProjectRuntime, GridPosition};
use std::{path::{Path, PathBuf}, fs};
fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/creator_demo") }

#[test]
fn component_and_entity_templates_are_valid() {
    assert!(EntityDocument::parse(&DocumentKind::Entity.template("test_entity")).is_ok());
    assert!(SceneDocument::parse(&DocumentKind::Scene.template("test_scene")).is_ok());
    let bad = DocumentKind::Entity.template("bad").replace("[stats]", "script = 'private.lua'\n[stats]");
    assert!(EntityDocument::parse(&bad).is_err());
    let doc = EntityDocument::parse(&creator::read_document(&root(), Path::new("entities/producer.toml")).unwrap()).unwrap();
    assert_eq!(doc.components.len(), 3);
    assert_eq!(doc.inventory.unwrap().cost, 50);
}

#[test]
fn choose_cost_cooldown_occupancy_and_lua_composition() {
    let mut r = ProjectRuntime::load(root()).unwrap();
    let mut i = r.inventory().unwrap();
    let cell = GridPosition {column: 1, row: 2};
    assert!(!i.started());
    assert!(i.place(&mut r.game, "producer", cell).is_err());
    i.toggle("producer").unwrap(); assert!(i.start().is_err());
    i.toggle("shooter").unwrap(); i.start().unwrap();
    let id = i.place(&mut r.game, "producer", cell).unwrap();
    assert_eq!(r.game.scene().resources().balance("sun").unwrap().amount, 250);
    assert!(i.place(&mut r.game, "shooter", cell).is_err());
    assert_eq!(r.game.scene().resources().balance("sun").unwrap().amount, 250);
    assert!(i.place(&mut r.game, "producer", GridPosition {column:2,row:2}).is_err());
    assert_eq!(i.remaining("producer", &r.game), 90);
    for _ in 0..90 { r.step().unwrap(); }
    assert_eq!(r.game.script_value(Some(id), "age"), Some(&serde_json::json!(90)));
    assert_eq!(r.game.scene().resources().balance("sun").unwrap().amount, 275);
    assert_eq!(i.remaining("producer", &r.game), 0);
    assert!(i.place(&mut r.game, "producer", GridPosition {column:2,row:2}).is_ok());
}

#[test]
fn preview_component_does_not_require_authored_scene() {
    let mut r = ProjectRuntime::load_with_scene(root(), None, false).unwrap();
    r.preview_component(Path::new("components/counter.lua")).unwrap();
    let id = r.game.active_objects()[0];
    r.step().unwrap();
    assert_eq!(r.game.script_value(Some(id), "ticks"), Some(&serde_json::json!(1)));
    assert_eq!(r.game.scene().id(), "default");
}

#[test]
fn document_creation_is_non_destructive_and_blocks_traversal() {
    let path = std::env::temp_dir().join(format!("veles_pre50_creator_test_{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let result = (|| {
        let doc = creator::create_document(&path, DocumentKind::Entity, "actor").unwrap();
        assert!(creator::create_document(&path, DocumentKind::Entity, "actor").is_err());
        assert!(creator::create_document(&path, DocumentKind::Entity, "../actor").is_err());
        let source = creator::read_document(&path, &doc).unwrap();
        assert!(EntityDocument::parse(&source).is_ok());
        assert!(creator::save_document(&path, Path::new("../outside.toml"), "test").is_err());
        assert_eq!(creator::list_files(&path,"entities",Some("toml")).unwrap(),vec![doc]);
    })();
    fs::remove_dir_all(path).unwrap(); result
}

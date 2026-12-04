use pvz2_engine::{Game, GameTick, WorldPosition, animation_catalog::AnimationCatalog};
use std::path::Path;

#[test]
fn project_catalog_attaches_animation() {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo"));
    let manifest = include_str!("../projects/pvz_demo/content/animations/animation_catalog.toml");
    let catalog = AnimationCatalog::load(root, manifest).unwrap();
    assert_eq!(catalog.len(), 1);
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml")).unwrap();
    let id = catalog.spawn(&mut game, "base:peashooter", WorldPosition { x: 0., y: 0. }).unwrap();
    assert!(game.animation_state(id).unwrap().1);
    game.step().unwrap();
    assert!(!game.draw_sprites(id).unwrap().is_empty());
}

#[test]
fn catalog_rejects_duplicate_and_missing_clip() {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo"));
    let valid = include_str!("../projects/pvz_demo/content/animations/animation_catalog.toml");
    assert!(AnimationCatalog::load(root, &format!("{valid}\n{valid}")).is_err());
    assert!(AnimationCatalog::load(root, &valid.replace("initial_clip = \"idle\"", "initial_clip = \"missing\"")).is_err());
}

#[test]
fn catalog_rejects_parent_traversal() {
    let manifest = r#"[[animation]]
definition = "base:test"
pam = "../outside.json"
"#;
    assert!(AnimationCatalog::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")), manifest).is_err());
}

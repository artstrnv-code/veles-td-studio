//! Regression checks for genuine PvZ2 resources extracted from user-supplied RSB.
use pvz2_engine::{
    Game, GameTick, WorldPosition,
    animation_catalog::AnimationCatalog,
    pam_import::import_pam_json,
    visual::AtlasResolver,
};
use std::path::Path;

#[test]
fn original_pam_clips_are_present() {
    let zombie = import_pam_json(include_str!("../projects/pvz_demo/content/animations/zombie_tutorial.pam.json"))
        .expect("real zombie PAM must import");
    let plant = import_pam_json(include_str!("../projects/pvz_demo/content/animations/peashooter_original.pam.json"))
        .expect("real Peashooter PAM must import");
    assert_eq!(zombie.images.len(), 41);
    assert_eq!(plant.images.len(), 37);
    assert_eq!(zombie.main.frames.len(), 468);
    for label in ["idle", "walk", "eat", "die"] {
        assert!(zombie.main.labels.contains_key(label), "missing zombie {label}");
    }
    for label in ["idle", "attack"] {
        assert!(plant.main.labels.contains_key(label), "missing plant {label}");
    }
}

#[test]
fn all_original_images_have_verified_atlas_rectangles() {
    let atlas = AtlasResolver::from_toml(include_str!("../projects/pvz_demo/content/atlas_manifest_exact.toml"))
        .expect("original atlas metadata");
    assert_eq!(atlas.len(), 78);
    for source in [
        include_str!("../projects/pvz_demo/content/animations/zombie_tutorial.pam.json"),
        include_str!("../projects/pvz_demo/content/animations/peashooter_original.pam.json"),
    ] {
        let pam = import_pam_json(source).unwrap();
        for image in &pam.images {
            let region = atlas.resolve(&image.resource_id)
                .unwrap_or_else(|| panic!("no verified atlas UV for {}", image.resource_id));
            assert!(region.draw_size()[0] > 0. && region.draw_size()[1] > 0.);
        }
    }
}

#[test]
fn real_animated_objects_render_independently() {
    let catalog = AnimationCatalog::load(
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")),
        include_str!("../projects/pvz_demo/content/animations/original_combat.toml"),
    ).unwrap();
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml")).unwrap();
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml")).unwrap();
    let plant = catalog.spawn(&mut game, "base:peashooter", WorldPosition { x: 250., y: 330. }).unwrap();
    let zombie = catalog.spawn(&mut game, "base:browncoat", WorldPosition { x: 650., y: 330. }).unwrap();
    game.set_direction(zombie, -1., 0.).unwrap();
    for _ in 0..4 { game.step().unwrap(); }
    assert_eq!(game.logical_animation_state(zombie), Some("walk"));
    assert!(!game.draw_sprites(plant).unwrap().is_empty());
    assert!(!game.draw_sprites(zombie).unwrap().is_empty());
}

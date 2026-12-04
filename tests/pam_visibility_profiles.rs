//! pre24.1: verify actual PvZ2 PAM default appearance and animation state changes.
use pvz2_engine::{
    Game, GameTick, WorldPosition,
    animation_catalog::AnimationCatalog,
    pam_import::import_pam_json,
    animation::AnimationPlayer,
};
use std::{path::Path, sync::Arc};

const PLANT: &str = include_str!("../projects/pvz_demo/content/animations/peashooter_original.pam.json");
const ZOMBIE: &str = include_str!("../projects/pvz_demo/content/animations/zombie_tutorial.pam.json");

fn scene() -> (Game, pvz2_engine::api::ObjectId, pvz2_engine::api::ObjectId) {
    let catalog = AnimationCatalog::load(
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")),
        include_str!("../projects/pvz_demo/content/animations/original_combat.toml"),
    ).unwrap();
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml")).unwrap();
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml")).unwrap();
    let plant = catalog.spawn(&mut game, "base:peashooter", WorldPosition{x:200.,y:200.}).unwrap();
    let zombie = catalog.spawn(&mut game, "base:browncoat", WorldPosition{x:600.,y:200.}).unwrap();
    game.step().unwrap();
    (game, plant, zombie)
}

#[test]
fn real_catalog_loads_and_hides_costumes() {
    let (game, plant, zombie) = scene();
    let plant_parts = game.draw_sprites(plant).unwrap();
    let zombie_parts = game.draw_sprites(zombie).unwrap();
    assert!(plant_parts.len() >= 5, "plant must retain normal animated layers");
    assert!(zombie_parts.len() >= 12, "zombie must retain normal body and head");
    // Each zombie armor and status effect is a separate optional named slot.
    assert!(zombie_parts.len() < 29);
}

#[test]
fn costumes_are_opt_in_per_instance() {
    let (mut game, plant, zombie) = scene();
    let original = game.draw_sprites(plant).unwrap().len();
    game.set_animation_sprite_visible(plant, "_custom", true).unwrap();
    let with_costumes = game.draw_sprites(plant).unwrap().len();
    assert!(with_costumes > original);
    assert!(game.draw_sprites(zombie).unwrap().len() >= 12);
    game.set_animation_sprite_visible(plant, "_custom", false).unwrap();
    assert_eq!(game.draw_sprites(plant).unwrap().len(), original);
}

#[test]
fn each_zombie_can_select_armor_without_changing_shared_pam() {
    let (mut game, _plant, zombie) = scene();
    let original = game.draw_sprites(zombie).unwrap().len();
    game.set_animation_sprite_visible(zombie, "zombie_armor_brick_norm", true).unwrap();
    assert!(game.draw_sprites(zombie).unwrap().len() > original);
    game.set_animation_sprite_visible(zombie, "zombie_armor_brick_norm", false).unwrap();
    assert_eq!(game.draw_sprites(zombie).unwrap().len(), original);
}

#[test]
fn invalid_sprite_name_does_not_mutate_visibility() {
    let asset = Arc::new(import_pam_json(ZOMBIE).unwrap());
    let mut player = AnimationPlayer::new(asset);
    player.play("idle", true).unwrap();
    player.set_hidden_sprites(&["ink".into()]).unwrap();
    let before = player.render_sprites().unwrap().len();
    assert!(player.set_hidden_sprites(&["butter".into(), "missing_sprite".into()]).is_err());
    assert_eq!(player.render_sprites().unwrap().len(), before);
}

#[test]
fn original_plant_firing_event_survives_visibility_filter() {
    let asset = Arc::new(import_pam_json(PLANT).unwrap());
    let mut player = AnimationPlayer::new(asset);
    player.set_hidden_sprites(&["_custom".into()]).unwrap();
    player.play("attack", false).unwrap();
    player.advance(20.0 / 30.0).unwrap();
    assert!(player.drain_events().iter().any(|ev| ev.name == "use_action"));
}

#[test]
fn death_is_terminal_and_does_not_revert_to_idle() {
    let (mut game, _plant, zombie) = scene();
    game.set_animation_state(zombie, "death", false).unwrap();
    for _ in 0..100 { game.step().unwrap(); }
    assert_eq!(game.logical_animation_state(zombie), Some("death"));
    assert!(!game.animation_state(zombie).unwrap().1);
}

#[test]
fn binary_fixed_point_frame_matrices_are_not_twenty_times_too_small() {
    let zombie = import_pam_json(ZOMBIE).unwrap();
    let plant = import_pam_json(PLANT).unwrap();
    // In the original pre24 conversion the matrix coefficient was about 0.05,
    // which made normal body parts nearly invisible. Binary frame changes are 16.16.
    let zombie_torso = zombie.main.frames[1].layers.iter()
        .find(|(index, _)| *index == 53).expect("zombie torso");
    assert!(zombie_torso.1.transform.a.abs() > 0.7);
    let plant_stem = plant.main.frames[1].layers.iter()
        .find(|(index, _)| *index == 8).expect("Peashooter stem");
    assert!(plant_stem.1.transform.a.abs() > 0.7);
}

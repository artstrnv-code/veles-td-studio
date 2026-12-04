//! Optional authored rates affect animation time, never the simulation clock.
use pvz2_engine::{Game, GameTick, WorldPosition, animation_catalog::AnimationCatalog};
use std::path::Path;

#[test]
fn catalog_rates_are_applied_to_states_and_restore_after_action() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/pvz_playtest");
    let catalog = AnimationCatalog::load(&root, include_str!("../projects/pvz_playtest/assets/animations/catalog.toml")).unwrap();
    let mut game = Game::new_neutral(GameTick::Hz30);
    game.definitions.add_toml("id = 'peashooter'\nfaction = 'defenders'\n[stats]\nhp = 150.0\n").unwrap();
    let id = catalog.spawn(&mut game, "peashooter", WorldPosition { x: 100., y: 100. }).unwrap();
    assert_eq!(game.animation_state(id).unwrap().3, 0.9);
    assert!(!game.draw_sprites(id).unwrap().is_empty());
    game.set_animation_state(id, "attack", false).unwrap();
    assert_eq!(game.animation_state(id).unwrap().3, 1.0);
    let mut markers = 0;
    for _ in 0..40 {
        game.step().unwrap();
        markers += game.drain_animation_events().iter().filter(|e| e.object == id && e.signal.name == "use_action").count();
    }
    assert_eq!(markers, 1);
    assert_eq!(game.logical_animation_state(id), Some("idle"));
    assert_eq!(game.animation_state(id).unwrap().3, 0.9);
    assert_eq!(game.tick_index(), 40);
}

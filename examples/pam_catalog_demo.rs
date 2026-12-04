//! Data-driven animation on a normal ECS entity, no graphics required.
use pvz2_engine::{Game, GameTick, WorldPosition, animation_catalog::AnimationCatalog};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo"));
    let catalog = AnimationCatalog::load(root, include_str!("../projects/pvz_demo/content/animations/animation_catalog.toml"))?;
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))?;
    let actor = catalog.spawn(&mut game, "base:peashooter", WorldPosition { x: 0., y: 0. })?;
    for _ in 0..10 { game.step()?; }
    println!("PAM animation: {:?}; parts: {}", game.animation_state(actor),
        game.draw_sprites(actor).unwrap_or(&[]).len());
    Ok(())
}

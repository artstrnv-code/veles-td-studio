//! Run without graphics: cargo run --example animated_combat_demo
use pvz2_engine::{Game, GameTick, WorldPosition, animation_catalog::AnimationCatalog,
    animated_combat::{AnimatedDuel, DuelConfig}, visual::{AtlasResolver, AttachmentRegistry}};
use std::path::Path;

fn run(armed: bool) -> Result<(), Box<dyn std::error::Error>> {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))?;
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))?;
    let catalog = AnimationCatalog::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")),
        include_str!("../projects/pvz_demo/content/animations/original_combat.toml"))?;
    let plant = catalog.spawn(&mut game, "base:peashooter", WorldPosition { x: 320., y: 340. })?;
    let zombie = catalog.spawn(&mut game, "base:browncoat", WorldPosition { x: 825., y: 340. })?;
    let config = DuelConfig::from_toml(include_str!("../projects/pvz_demo/content/animated_duel.toml"))?;
    let atlas = AtlasResolver::from_toml(include_str!("../projects/pvz_demo/content/atlas_manifest_exact.toml"))?;
    let sockets = AttachmentRegistry::from_toml(include_str!("../projects/pvz_demo/content/animations/original_attachments.toml"))?;
    let mut duel = AnimatedDuel::new(&mut game, plant, zombie, config)?;
    duel.auto_shoot = armed;
    duel.walking = !armed; // isolate the respective attack paths
    let mut shots = 0;
    let mut bites = 0;
    for _ in 0..2000 {
        let r = duel.step(&mut game, &atlas, &sockets)?;
        if r.missing_sockets > 0 { return Err("missing muzzle socket".into()); }
        shots += r.projectiles.len();
        bites += r.bites;
        game.drain_events();
        if !game.contains(plant) || !game.contains(zombie) { break; }
    }
    println!("armed={armed}, shots={shots}, bites={bites}, plant_hp={:?}, zombie_hp={:?}",
        game.health(plant), game.health(zombie));
    let success = if armed {
        game.contains(plant) && !game.contains(zombie) && shots >= 10 && bites == 0
    } else {
        !game.contains(plant) && game.contains(zombie) && shots == 0 && bites == 30
    };
    if !success { return Err("unexpected combat outcome".into()); }
    Ok(())
}
fn main() {
    match run(true).and_then(|_| run(false)) {
        Ok(()) => println!("TEST SUCCESS"),
        Err(e) => { eprintln!("TEST FAILED: {e}"); std::process::exit(1); }
    }
}

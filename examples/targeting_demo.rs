//! Run `cargo run --example targeting_demo` for an asset-free TD targeting check.
//! Uses the same public API that user-created games receive.
use pvz2_engine::{
    Game, GameTick, WorldPosition,
    targeting::{Detection, TargetSelection, TargetingProfile},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/examples/line_turret.toml"))?;
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/examples/target_dummy.toml"))?;
    game.set_faction_relation("defenders", "invaders", true);

    let turret = game.spawn("demo:line_turret", WorldPosition { x: 0.0, y: 0.0 })?;
    let on_line = game.spawn("demo:target_dummy", WorldPosition { x: 150.0, y: 0.0 })?;
    let off_line = game.spawn("demo:target_dummy", WorldPosition { x: 120.0, y: 60.0 })?;
    for entity in [turret, on_line, off_line] {
        game.set_direction(entity, 0.0, 0.0)?;
    }

    // The turret's profile comes from TOML and overrides legacy circular range.
    let before = game.health(on_line).expect("target HP");
    game.step()?;
    assert!(game.health(on_line).expect("target HP") < before);
    assert_eq!(game.health(off_line), Some(100.0));
    println!("TOML line-targeting: success");

    // A different query can be assembled at runtime with no special classes.
    let custom_profile = TargetingProfile {
        detection: Detection::All,
        selection: TargetSelection::Nearest,
        require_hostile: true,
        faction: None,
        min_health: None,
        max_health: None,
    };
    let results = game.query_targets_with(turret, &custom_profile, |candidate| {
        candidate.position.1 > 30.0
    })?;
    assert_eq!(results, vec![off_line]);
    println!("Custom predicate: success");
    Ok(())
}

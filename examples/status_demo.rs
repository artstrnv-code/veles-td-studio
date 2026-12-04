//! Standalone pre9 demonstration; success is conditional on actual gameplay checks.
use pvz2_engine::{Game, GameTick, WorldPosition, foundation::GameEvent};

fn run() -> Result<(), String> {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))
        .map_err(|e| e.to_string())?;
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))
        .map_err(|e| e.to_string())?;
    let plant = game
        .spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 })
        .map_err(|e| e.to_string())?;
    let zombie = game
        .spawn("base:browncoat", WorldPosition { x: 500.0, y: 0.0 })
        .map_err(|e| e.to_string())?;
    game.set_direction(plant, 0.0, 0.0)
        .map_err(|e| e.to_string())?;
    game.set_direction(zombie, 0.0, 0.0)
        .map_err(|e| e.to_string())?;
    let before = game.health(zombie).ok_or("missing zombie HP")?;
    let applied = game
        .apply_periodic_damage(
            zombie,
            Some(plant),
            "demo:burn".into(),
            5.0,
            1.0,
            0.2,
            Some("fire".into()),
        )
        .map_err(|e| e.to_string())?;
    if !applied {
        return Err("faction rejected expected status".into());
    }
    for _ in 0..30 {
        game.step().map_err(|e| e.to_string())?;
    }
    let after = game.health(zombie).ok_or("missing zombie HP")?;
    let events = game.drain_events();
    let ticks = events
        .iter()
        .filter(|e| matches!(e, GameEvent::StatusTick { .. }))
        .count();
    let expired = events
        .iter()
        .any(|e| matches!(e, GameEvent::StatusExpired { .. }));
    if ticks != 5 || (before - after - 25.0).abs() > 0.0001 || !expired {
        return Err(format!(
            "expected 5 damage ticks and expiration; got ticks={ticks}, hp={before}->{after}, expired={expired}"
        ));
    }
    println!("[STATUS] 5 periodic ticks ........ OK");
    println!("[STATUS] Damage 25 ............ OK");
    println!("[STATUS] Expiration ........... OK");
    println!(
        "================================\nTEST SUCCESS\nPassed: 3\nFailed: 0\n================================"
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("TEST FAILED: {error}");
        std::process::exit(1);
    }
}

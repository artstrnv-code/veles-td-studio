//! Headless event-driven ability example. Run: cargo run --example ability_demo
use pvz2_engine::{Game, GameTick, WorldPosition, scripting::LuaRuntime};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))?;
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))?;
    let plant = game.spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 })?;
    let zombie = game.spawn("base:browncoat", WorldPosition { x: 100.0, y: 0.0 })?;
    let lua = LuaRuntime::new()?;
    lua.run(&format!(
        r#"
        engine.on('ability_activated', function(event)
            if event.key == 'pulse' then
                engine.deal_damage_from(event.object, {zombie}, 10, 'physical')
            end
        end)
    "#,
        zombie = zombie.0
    ))?;
    game.configure_ability(plant, "pulse".into(), 1.0)?;
    game.drain_events();
    let before = game.health(zombie).ok_or("missing zombie HP")?;
    if !game.activate_ability(plant, "pulse")? {
        return Err("ability did not activate".into());
    }
    game.dispatch_lua_events(&lua)?;
    let after = game.health(zombie).ok_or("missing zombie HP")?;
    if !(after < before) {
        return Err("ability produced no damage".into());
    }
    if game.activate_ability(plant, "pulse")? {
        return Err("cooldown was ignored".into());
    }
    println!("[ABILITY] Lua event dispatch OK | HP: {before} -> {after}");
    println!(
        "================================\nTEST SUCCESS\nPassed: 3\nFailed: 0\n================================"
    );
    Ok(())
}

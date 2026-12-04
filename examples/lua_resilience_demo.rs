//! Demonstrates a faulty mod script without stopping another object's logic.
use pvz2_engine::{Game, GameTick, WorldPosition, scripting::LuaRuntime};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))?;
    let lua = LuaRuntime::new()?;

    let faulty = game.spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 })?;
    let healthy = game.spawn("base:peashooter", WorldPosition { x: 100.0, y: 0.0 })?;
    lua.run(&format!(r#"
        engine.bind_behavior({}, {{on_update = function(ctx)
            engine.set_damage(ctx.id, 999)
            error("example script failure")
        end}})
        engine.bind_behavior({}, {{on_update = function(ctx)
            engine.set_damage(ctx.id, 42)
        end}})
    "#, faulty.0, healthy.0))?;

    for fault in game.step_scripted_resilient(&lua)? {
        println!("Lua fault: object={}, hook={}, error={}", fault.object.0, fault.hook, fault.message);
    }
    println!("Healthy damage: {:?}", game.attack_damage(healthy));
    assert_eq!(game.attack_damage(healthy), Some(42.0));
    assert_ne!(game.attack_damage(faulty), Some(999.0));
    Ok(())
}

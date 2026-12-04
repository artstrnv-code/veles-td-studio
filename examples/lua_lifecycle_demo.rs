//! Usage: cargo run --example lua_lifecycle_demo
//! The example has no PvZ-specific entity classes and no graphical dependency.
use pvz2_engine::{Game, GameTick, WorldPosition, scripting::LuaRuntime};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/examples/target_dummy.toml"))?;
    let object = game.spawn("demo:target_dummy", WorldPosition { x: 40.0, y: 20.0 })?;
    game.set_direction(object, 0.0, 0.0)?;

    let lua = LuaRuntime::new()?;
    lua.run(&format!(
        r#"
        engine.bind_behavior({}, {{
            on_spawn = function(ctx)
                print("spawn:", ctx.id)
            end,
            on_update = function(ctx)
                if ctx.tick % 30 == 0 then
                    print("update:", ctx.id, "tick:", ctx.tick)
                end
            end,
            on_despawn = function(ctx)
                print("despawn:", ctx.id)
            end
        }})
        "#,
        object.0
    ))?;

    for _ in 0..60 {
        game.step_scripted(&lua)?;
    }
    game.despawn(object)?;
    game.dispatch_script_events(&lua)?;
    println!("LUA LIFECYCLE SUCCESS");
    Ok(())
}

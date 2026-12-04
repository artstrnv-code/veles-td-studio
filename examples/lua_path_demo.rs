//! Demo of routing a generic entity using commands queued from Lua.
//! cargo run --example lua_path_demo
use pvz2_engine::{Game, GameApi, GameTick, WorldPosition, scripting::LuaRuntime};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))?;
    let actor = game.spawn("base:browncoat", WorldPosition { x: 0., y: 0. })?;
    game.set_direction(actor, 0., 0.)?;

    let lua = LuaRuntime::new()?;
    lua.run(&format!(
        "engine.set_path({}, {{{{40, 0}}, {{40, 25}}, {{80, 25}}}}, false)",
        actor.0
    ))?;
    let mut api = GameApi::default();
    for command in lua.take_commands()? {
        api.push(command);
    }
    game.apply(&mut api)?;
    for _ in 0..120 {
        game.step()?;
    }
    println!("Lua waypoint result: {:?}", game.position(actor));
    Ok(())
}

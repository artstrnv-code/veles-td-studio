//! cargo run --example lua_project_demo
use pvz2_engine::{Game, GameTick, WorldPosition, scripting::LuaRuntime};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut game = Game::new(GameTick::Hz30);
    let lua = LuaRuntime::new()?;
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo"));
    lua.load_project_definition(
        &mut game,
        root,
        Path::new("content/examples/scripted_dummy.toml"),
    )?;
    let first = game.spawn("demo:scripted_dummy", WorldPosition { x: 0.0, y: 0.0 })?;
    let second = game.spawn("demo:scripted_dummy", WorldPosition { x: 0.0, y: 40.0 })?;
    for _ in 0..3 {
        game.step_scripted(&lua)?;
    }
    println!("Lua project demo: entities {} and {} initialized", first.0, second.0);
    Ok(())
}

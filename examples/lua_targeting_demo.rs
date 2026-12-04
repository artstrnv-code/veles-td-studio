//! Run: cargo run --example lua_targeting_demo
//! Generic line-defense project: Lua filters the automatic targeting candidates.
use pvz2_engine::{Game, GameApi, GameTick, WorldPosition, scripting::LuaRuntime};

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/examples/line_turret.toml"))?;
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/examples/target_dummy.toml"))?;
    let turret = game.spawn("demo:line_turret", WorldPosition { x: 0., y: 0. })?;
    let near = game.spawn("demo:target_dummy", WorldPosition { x: 35., y: 0. })?;
    let far = game.spawn("demo:target_dummy", WorldPosition { x: 90., y: 0. })?;
    game.set_direction(near, 0., 0.)?;
    game.set_direction(far, 0., 0.)?;

    let lua = LuaRuntime::new()?;
    lua.run(include_str!("../projects/pvz_demo/scripts/lua_targeting_demo.lua"))?;
    let mut api = GameApi::default();
    for command in lua.take_commands()? {
        api.push(command);
    }
    game.apply(&mut api)?;
    game.step_with_lua(&lua)?;

    let near_hp = game.health(near).ok_or("near target missing HP")?;
    let far_hp = game.health(far).ok_or("far target missing HP")?;
    println!("Turret {:?}, near HP {near_hp}, far HP {far_hp}", turret);
    if near_hp >= 100.0 || far_hp != 100.0 {
        return Err("Lua target filter did not select only the near target".into());
    }
    println!("LUA TARGETING SUCCESS");
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("LUA TARGETING FAILED: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

//! Lua command queue integration for generic paths and projectile trajectories.
use pvz2_engine::{Game, GameApi, GameTick, WorldPosition, scripting::LuaRuntime};

fn world() -> Game {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))
        .unwrap();
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))
        .unwrap();
    game
}

fn apply_lua(game: &mut Game, lua: &LuaRuntime) {
    let mut api = GameApi::default();
    for command in lua.take_commands().unwrap() {
        api.push(command);
    }
    game.apply(&mut api).unwrap();
}

#[test]
fn lua_route_queues_then_moves_around_waypoints() {
    let mut game = world();
    let id = game
        .spawn("base:browncoat", WorldPosition { x: 0., y: 0. })
        .unwrap();
    game.set_direction(id, 0., 0.).unwrap();
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!(
        "engine.set_path({}, {{{{10, 0}}, {{10, 10}}, {{20, 10}}}}, false)",
        id.0
    ))
    .unwrap();
    assert_eq!(game.path_state(id), None); // no direct ECS mutation from Lua
    apply_lua(&mut game, &lua);
    assert_eq!(game.path_state(id), Some((0, false)));
    for _ in 0..300 {
        game.step().unwrap();
    }
    let pos = game.position(id).unwrap();
    assert!((pos.x - 20.).abs() < 0.01);
    assert!((pos.y - 10.).abs() < 0.01);
    assert_eq!(game.path_state(id), Some((3, true)));
    lua.run(&format!("engine.clear_path({})", id.0)).unwrap();
    apply_lua(&mut game, &lua);
    assert_eq!(game.path_state(id), None);
}

#[test]
fn lua_sets_and_clears_sine_on_existing_projectile() {
    let mut game = world();
    let shooter = game
        .spawn("base:peashooter", WorldPosition { x: 0., y: 0. })
        .unwrap();
    game.set_direction(shooter, 0., 0.).unwrap();
    let projectile = game
        .fire_projectile(shooter, (1., 0.), 10., 30., 1., 4., None)
        .unwrap();
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!(
        "engine.set_projectile_sine({}, 10, math.pi, 0)",
        projectile.0
    ))
    .unwrap();
    apply_lua(&mut game, &lua);
    for _ in 0..15 {
        game.step().unwrap();
    }
    let pos = game.position(projectile).unwrap();
    assert!((pos.x - 15.).abs() < 0.1);
    assert!((pos.y - 10.).abs() < 0.2);
    lua.run(&format!(
        "engine.clear_projectile_trajectory({})",
        projectile.0
    ))
    .unwrap();
    apply_lua(&mut game, &lua);
    for _ in 0..5 {
        game.step().unwrap();
    }
    let later = game.position(projectile).unwrap();
    assert!((later.y - pos.y).abs() < 0.01);
}

#[test]
fn lua_rejects_invalid_paths_and_trajectory_parameters() {
    let lua = LuaRuntime::new().unwrap();
    assert!(lua.run("engine.set_path(1, {}, false)").is_err());
    assert!(lua.run("engine.set_path(1, {{0/0, 1}}, false)").is_err());
    assert!(lua.run("engine.set_projectile_sine(1, 1e9, 1, 0)").is_err());
    assert!(lua.take_commands().unwrap().is_empty());
}

#[test]
fn trajectory_rejects_non_projectiles_at_apply_boundary() {
    let mut game = world();
    let id = game
        .spawn("base:peashooter", WorldPosition { x: 0., y: 0. })
        .unwrap();
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!("engine.set_projectile_sine({}, 10, 1, 0)", id.0))
        .unwrap();
    let mut api = GameApi::default();
    for command in lua.take_commands().unwrap() {
        api.push(command);
    }
    assert!(game.apply(&mut api).is_err());
}

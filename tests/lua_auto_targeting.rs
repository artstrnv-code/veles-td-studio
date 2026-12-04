//! Lua-driven automatic weapon filtering must be deterministic and explicit.
use pvz2_engine::{
    Game, GameApi, GameTick, WorldPosition,
    combat::WeaponSpec,
    scripting::LuaRuntime,
    targeting::{Detection, TargetSelection, TargetingProfile},
};

fn make_world() -> (
    Game,
    pvz2_engine::api::ObjectId,
    pvz2_engine::api::ObjectId,
    pvz2_engine::api::ObjectId,
) {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/examples/line_turret.toml"))
        .unwrap();
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/examples/target_dummy.toml"))
        .unwrap();
    let shooter = game
        .spawn("demo:line_turret", WorldPosition { x: 0., y: 0. })
        .unwrap();
    let near = game
        .spawn("demo:target_dummy", WorldPosition { x: 35., y: 0. })
        .unwrap();
    let far = game
        .spawn("demo:target_dummy", WorldPosition { x: 90., y: 0. })
        .unwrap();
    for id in [shooter, near, far] {
        game.set_direction(id, 0., 0.).unwrap();
    }
    game.configure_targeting(
        shooter,
        TargetingProfile {
            detection: Detection::Line {
                dx: 1.,
                dy: 0.,
                length: 120.,
                half_width: 5.,
            },
            selection: TargetSelection::FarthestForward,
            require_hostile: false,
            faction: None,
            min_health: None,
            max_health: None,
        },
    )
    .unwrap();
    game.configure_weapon(
        shooter,
        WeaponSpec {
            range: 120.,
            interval_seconds: 0.5,
            projectile_speed: 0.,
            projectile_radius: 0.,
            projectile_lifetime: 0.,
            damage_kind: None,
        },
    )
    .unwrap();
    (game, shooter, near, far)
}

#[test]
fn lua_filter_is_invoked_by_automatic_weapon() {
    let (mut game, shooter, near, far) = make_world();
    let lua = LuaRuntime::new().unwrap();
    lua.run("function only_near(t) return t.x < 50 end")
        .unwrap();
    game.set_lua_target_predicate(shooter, "only_near").unwrap();
    let (near_hp, far_hp) = (game.health(near).unwrap(), game.health(far).unwrap());
    game.step_with_lua(&lua).unwrap();
    assert!(game.health(near).unwrap() < near_hp);
    assert_eq!(game.health(far).unwrap(), far_hp);
}

#[test]
fn missing_runtime_does_not_silently_ignore_filter() {
    let (mut game, shooter, _, _) = make_world();
    game.set_lua_target_predicate(shooter, "only_near").unwrap();
    let tick = game.tick_index();
    assert!(game.step().is_err());
    assert_eq!(game.tick_index(), tick);
}

#[test]
fn lua_api_can_queue_and_clear_predicate() {
    let (mut game, shooter, near, far) = make_world();
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!(
        "function select_near(t) return t.x < 50 end\nengine.set_target_predicate({}, 'select_near')",
        shooter.0
    )).unwrap();
    let mut api = GameApi::default();
    for cmd in lua.take_commands().unwrap() {
        api.push(cmd);
    }
    game.apply(&mut api).unwrap();
    game.step_with_lua(&lua).unwrap();
    assert!(game.health(near).unwrap() < 100.);
    assert_eq!(game.health(far).unwrap(), 100.);

    lua.run(&format!("engine.clear_target_predicate({})", shooter.0))
        .unwrap();
    let mut api = GameApi::default();
    for cmd in lua.take_commands().unwrap() {
        api.push(cmd);
    }
    game.apply(&mut api).unwrap();
    // The next weapon shot uses the configured farthest-forward policy.
    for _ in 0..20 {
        game.step().unwrap();
    }
    assert!(game.health(far).unwrap() < 100.);
}

#[test]
fn failed_lua_callback_returns_script_error() {
    let (mut game, shooter, _, _) = make_world();
    let lua = LuaRuntime::new().unwrap();
    lua.run("function broken(t) error('callback failed') end")
        .unwrap();
    game.set_lua_target_predicate(shooter, "broken").unwrap();
    let error = game.step_with_lua(&lua).unwrap_err().to_string();
    assert!(error.contains("callback failed"), "{error}");
}

#[test]
fn invalid_callback_names_are_rejected() {
    let (mut game, shooter, _, _) = make_world();
    assert!(
        game.set_lua_target_predicate(shooter, "broken.name")
            .is_err()
    );
    assert!(game.set_lua_target_predicate(shooter, "1invalid").is_err());
    assert!(game.set_lua_target_predicate(shooter, "").is_err());
}

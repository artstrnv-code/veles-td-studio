//! pre8 integration tests: event subscriptions, safe command boundary, cooldowns.
use pvz2_engine::{
    Game, GameApi, GameTick, WorldPosition, api::ObjectId, foundation::GameEvent,
    scripting::LuaRuntime,
};

fn setup() -> (Game, ObjectId, ObjectId) {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))
        .unwrap();
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))
        .unwrap();
    let plant = game
        .spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 })
        .unwrap();
    let zombie = game
        .spawn("base:browncoat", WorldPosition { x: 100.0, y: 0.0 })
        .unwrap();
    game.set_direction(plant, 0.0, 0.0).unwrap();
    game.set_direction(zombie, 0.0, 0.0).unwrap();
    (game, plant, zombie)
}

#[test]
fn ability_event_invokes_lua_effect_via_queued_api() {
    let (mut game, plant, zombie) = setup();
    let lua = LuaRuntime::new().unwrap();
    game.configure_ability(plant, "blast".into(), 1.0).unwrap();
    lua.run(&format!(
        r#"
        engine.on('ability_activated', function(e)
            assert(e.object == {plant} and e.key == 'blast')
            engine.deal_damage_from(e.object, {zombie}, 15, 'physical')
        end)
    "#,
        plant = plant.0,
        zombie = zombie.0
    ))
    .unwrap();
    game.drain_events();
    let hp = game.health(zombie).unwrap();
    assert!(game.activate_ability(plant, "blast").unwrap());
    assert_eq!(game.health(zombie), Some(hp)); // subscriber not executed prematurely
    assert_eq!(game.dispatch_lua_events(&lua).unwrap(), 1);
    assert_eq!(game.health(zombie), Some(hp - 15.0));
    assert!(game.drain_events().iter().any(|e| matches!(e, GameEvent::Damage { source: Some(s), target, .. } if *s == plant && *target == zombie)));
}

#[test]
fn ability_cooldown_advances_only_in_fixed_ticks() {
    let (mut game, plant, _zombie) = setup();
    game.configure_ability(plant, "special".into(), 1.0)
        .unwrap();
    assert!(game.activate_ability(plant, "special").unwrap());
    assert!(!game.activate_ability(plant, "special").unwrap());
    assert!(game.ability_cooldown_remaining(plant, "special").unwrap() > 0.0);
    for _ in 0..31 {
        game.step().unwrap();
    }
    assert_eq!(game.ability_cooldown_remaining(plant, "special"), Some(0.0));
    assert!(game.activate_ability(plant, "special").unwrap());
}

#[test]
fn failing_lua_handler_does_not_commit_prior_commands() {
    let (mut game, plant, zombie) = setup();
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!(
        r#"
        engine.on('ability_activated', function(e)
            engine.deal_damage_from(e.object, {zombie}, 30, 'physical')
            error('intentional test failure')
        end)
    "#,
        zombie = zombie.0
    ))
    .unwrap();
    game.configure_ability(plant, "fault".into(), 0.0).unwrap();
    game.drain_events();
    game.activate_ability(plant, "fault").unwrap();
    let hp = game.health(zombie);
    assert!(game.dispatch_lua_events(&lua).is_err());
    assert_eq!(game.health(zombie), hp);
    assert!(
        game.drain_events()
            .iter()
            .any(|e| matches!(e, GameEvent::AbilityActivated { key, .. } if key == "fault"))
    );
    assert!(lua.take_commands().unwrap().is_empty());
}

#[test]
fn lua_ability_commands_share_rust_queue() {
    let (mut game, plant, _zombie) = setup();
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!(
        "engine.configure_ability({}, 'flash', 2); engine.activate_ability({}, 'flash')",
        plant.0, plant.0
    ))
    .unwrap();
    let mut api = GameApi::default();
    for command in lua.take_commands().unwrap() {
        api.push(command);
    }
    game.drain_events();
    game.apply(&mut api).unwrap();
    assert!(game.ability_cooldown_remaining(plant, "flash").unwrap() > 0.0);
    assert!(game.drain_events().iter().any(|e| matches!(e, GameEvent::AbilityActivated { object, key } if *object == plant && key == "flash")));
}

#[test]
fn event_dispatch_does_not_recursively_dispatch_generated_events() {
    let (mut game, plant, zombie) = setup();
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!(
        r#"
        n = 0
        engine.on('ability_activated', function(e)
            engine.deal_damage_from(e.object, {zombie}, 1, 'physical')
        end)
        engine.on('damage', function(e)
            n = n + 1
        end)
    "#,
        zombie = zombie.0
    ))
    .unwrap();
    game.configure_ability(plant, "zap".into(), 0.0).unwrap();
    game.drain_events();
    game.activate_ability(plant, "zap").unwrap();
    assert_eq!(game.dispatch_lua_events(&lua).unwrap(), 1);
    lua.run("assert(n == 0)").unwrap();
    assert!(game.dispatch_lua_events(&lua).unwrap() > 0);
    lua.run("assert(n == 1)").unwrap();
}

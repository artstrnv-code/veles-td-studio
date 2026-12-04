//! pre9 integration tests for deterministic periodic statuses and Lua event delivery.
use pvz2_engine::{
    Game, GameApi, GameTick, WorldPosition, api::ObjectId, foundation::GameEvent,
    scripting::LuaRuntime,
};

fn setup(tick: GameTick) -> (Game, ObjectId, ObjectId) {
    let mut game = Game::new(tick);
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
        .spawn("base:browncoat", WorldPosition { x: 500.0, y: 0.0 })
        .unwrap();
    game.set_direction(plant, 0.0, 0.0).unwrap();
    game.set_direction(zombie, 0.0, 0.0).unwrap();
    game.drain_events();
    (game, plant, zombie)
}

#[test]
fn dot_runs_at_fixed_intervals_and_expires() {
    let (mut game, plant, zombie) = setup(GameTick::Hz30);
    let hp = game.health(zombie).unwrap();
    assert!(
        game.apply_periodic_damage(
            zombie,
            Some(plant),
            "burn".into(),
            5.0,
            1.0,
            0.25,
            Some("fire".into())
        )
        .unwrap()
    );
    assert!(game.has_periodic_damage(zombie, "burn"));
    for _ in 0..7 {
        game.step().unwrap();
    }
    assert_eq!(game.health(zombie), Some(hp));
    game.step().unwrap();
    assert_eq!(game.health(zombie), Some(hp - 5.0));
    for _ in 0..22 {
        game.step().unwrap();
    }
    // interval is ceil(0.25 * 30) = 8 ticks; ticks 8,16,24.
    assert_eq!(game.health(zombie), Some(hp - 15.0));
    assert!(!game.has_periodic_damage(zombie, "burn"));
    let events = game.drain_events();
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, GameEvent::StatusTick { .. }))
            .count(),
        3
    );
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, GameEvent::StatusExpired { .. }))
            .count(),
        1
    );
    assert!(events.iter().any(|e| matches!(e, GameEvent::Damage { source: Some(s), target, .. } if *s == plant && *target == zombie)));
}

#[test]
fn refresh_replaces_same_key_and_resets_timer() {
    let (mut game, plant, zombie) = setup(GameTick::Hz30);
    let hp = game.health(zombie).unwrap();
    game.apply_periodic_damage(zombie, Some(plant), "poison".into(), 3.0, 1.0, 0.2, None)
        .unwrap();
    for _ in 0..5 {
        game.step().unwrap();
    }
    game.apply_periodic_damage(zombie, Some(plant), "poison".into(), 7.0, 1.0, 0.2, None)
        .unwrap();
    for _ in 0..5 {
        game.step().unwrap();
    }
    assert_eq!(game.health(zombie), Some(hp));
    game.step().unwrap();
    assert_eq!(game.health(zombie), Some(hp - 7.0));
}

#[test]
fn environmental_effect_and_explicit_removal() {
    let (mut game, _plant, zombie) = setup(GameTick::Hz60);
    game.apply_periodic_damage(zombie, None, "acid".into(), 2.0, 1.0, 0.1, None)
        .unwrap();
    for _ in 0..6 {
        game.step().unwrap();
    }
    assert!(game.remove_periodic_damage(zombie, "acid").unwrap());
    assert!(!game.remove_periodic_damage(zombie, "acid").unwrap());
    let hp = game.health(zombie);
    for _ in 0..100 {
        game.step().unwrap();
    }
    assert_eq!(game.health(zombie), hp);
    assert!(
        game.drain_events()
            .iter()
            .any(|e| matches!(e, GameEvent::StatusRemoved { key, .. } if key == "acid"))
    );
}

#[test]
fn friendly_faction_cannot_apply_hostile_status() {
    let (mut game, plant, zombie) = setup(GameTick::Hz30);
    game.set_faction(zombie, "plants").unwrap();
    assert!(
        !game
            .apply_periodic_damage(zombie, Some(plant), "fire".into(), 10.0, 1.0, 0.1, None)
            .unwrap()
    );
    assert!(!game.has_periodic_damage(zombie, "fire"));
}

#[test]
fn status_survives_source_despawn() {
    let (mut game, plant, zombie) = setup(GameTick::Hz30);
    let hp = game.health(zombie).unwrap();
    game.apply_periodic_damage(zombie, Some(plant), "burn".into(), 4.0, 1.0, 0.1, None)
        .unwrap();
    game.despawn(plant).unwrap();
    for _ in 0..3 {
        game.step().unwrap();
    }
    assert_eq!(game.health(zombie), Some(hp - 4.0));
}

#[test]
fn queued_lua_status_and_event_callback() {
    let (mut game, plant, zombie) = setup(GameTick::Hz30);
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!(
        r#"
        received = 0
        engine.on('status_tick', function(e)
            assert(e.key == 'burn' and e.source == {plant} and e.target == {zombie})
            received = received + 1
        end)
        engine.apply_periodic_damage({zombie}, {plant}, 'burn', 3, 1, 0.1, 'fire')
    "#,
        plant = plant.0,
        zombie = zombie.0
    ))
    .unwrap();
    let mut api = GameApi::default();
    for command in lua.take_commands().unwrap() {
        api.push(command);
    }
    game.apply(&mut api).unwrap();
    game.drain_events();
    for _ in 0..3 {
        game.step().unwrap();
    }
    game.dispatch_lua_events(&lua).unwrap();
    lua.run("assert(received == 1)").unwrap();
}

#[test]
fn invalid_status_cannot_enter_queue() {
    let mut api = GameApi::default();
    assert!(
        api.apply_periodic_damage(ObjectId(1), None, "bad", -1.0, 1.0, 0.1, None)
            .is_err()
    );
    assert!(
        api.apply_periodic_damage(ObjectId(1), None, "bad", 1.0, 0.0, 0.1, None)
            .is_err()
    );
    assert!(api.take_commands().is_empty());
}

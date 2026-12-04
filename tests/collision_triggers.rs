use pvz2_engine::{Game, GameTick, WorldPosition, GameApi, api::ObjectId,
    collision::CollisionFilter, foundation::{GameEvent, LocalTransform}, scripting::LuaRuntime};

fn setup() -> (Game, ObjectId, ObjectId) {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml")).unwrap();
    let a = game.spawn("base:peashooter", WorldPosition { x: 0., y: 0. }).unwrap();
    let b = game.spawn("base:peashooter", WorldPosition { x: 8., y: 0. }).unwrap();
    game.set_collider(a, 5., 5., true).unwrap();
    game.set_collider(b, 5., 5., false).unwrap();
    game.drain_events();
    (game, a, b)
}
#[test]
fn enter_stay_exit_and_queries() {
    let (mut game, a, b) = setup();
    game.step().unwrap();
    let events = game.drain_events();
    assert!(events.contains(&GameEvent::CollisionEnter { first: a, second: b }));
    assert!(events.contains(&GameEvent::TriggerEnter { sensor: a, other: b }));
    assert_eq!(game.trigger_occupants(a), vec![b]);
    assert_eq!(game.collision_contacts(b), vec![a]);
    assert!(game.trigger_occupants(b).is_empty());
    game.step().unwrap();
    let events = game.drain_events();
    assert!(events.contains(&GameEvent::TriggerStay { sensor: a, other: b }));
    assert!(events.contains(&GameEvent::CollisionStay { first: a, second: b }));
    assert!(!events.contains(&GameEvent::TriggerEnter { sensor: a, other: b }));
    game.set_transform(b, LocalTransform::translation(40., 0.)).unwrap();
    game.step().unwrap();
    assert!(game.drain_events().contains(&GameEvent::TriggerExit { sensor: a, other: b }));
    assert!(game.trigger_occupants(a).is_empty());
}
#[test]
fn masks_are_mutual_and_offset_is_used() {
    let (mut game, a, b) = setup();
    game.set_collision_filter(a, CollisionFilter { membership: 1, mask: 2 }).unwrap();
    game.set_collision_filter(b, CollisionFilter { membership: 2, mask: 4 }).unwrap();
    game.step().unwrap();
    assert!(game.collision_contacts(a).is_empty());
    game.set_collision_filter(b, CollisionFilter { membership: 2, mask: 1 }).unwrap();
    game.set_collider_offset(b, 20., 0.).unwrap();
    game.step().unwrap();
    assert!(game.collision_contacts(a).is_empty());
    game.set_collider_offset(b, 0., 0.).unwrap();
    game.step().unwrap();
    assert_eq!(game.trigger_occupants(a), vec![b]);
    game.set_collision_filter(a, CollisionFilter { membership: 1, mask: 0 }).unwrap();
    game.step().unwrap();
    assert!(game.drain_events().contains(&GameEvent::TriggerExit { sensor: a, other: b }));
}
#[test]
fn despawn_and_remove_collider_emit_one_exit() {
    let (mut game, a, b) = setup();
    game.step().unwrap(); game.drain_events();
    game.remove_collider(b).unwrap();
    assert!(game.drain_events().contains(&GameEvent::TriggerExit { sensor: a, other: b }));
    game.step().unwrap(); assert!(game.drain_events().is_empty());
    game.set_collider(b, 5., 5., true).unwrap();
    game.step().unwrap();
    assert_eq!(game.trigger_occupants(b), vec![a]);
    game.drain_events(); game.despawn(b).unwrap();
    let events = game.drain_events();
    assert_eq!(events.iter().filter(|e| matches!(e, GameEvent::TriggerExit { .. })).count(), 2);
    assert_eq!(events.last(), Some(&GameEvent::Despawned(b)));
    game.step().unwrap(); assert!(game.drain_events().is_empty());
}
#[test]
fn lua_receives_sensor_payload_and_uses_queue() {
    let (mut game, a, b) = setup();
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!("engine.on('trigger_enter', function(e) assert(e.sensor == {} and e.other == {}); engine.remove_collider(e.other) end)", a.0, b.0)).unwrap();
    game.step().unwrap(); game.dispatch_lua_events(&lua).unwrap();
    assert!(game.trigger_occupants(a).is_empty());
    assert!(game.drain_events().contains(&GameEvent::TriggerExit { sensor: a, other: b }));
    let mut api = GameApi::default();
    api.set_collision_filter(a, CollisionFilter { membership: 1, mask: 0 });
    game.apply(&mut api).unwrap();
}

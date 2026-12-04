//! Regression checks for per-object behavior lifecycle and deferred commands.
use pvz2_engine::{Game, GameTick, WorldPosition, scripting::LuaRuntime};

fn world() -> (Game, pvz2_engine::api::ObjectId, LuaRuntime) {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/examples/target_dummy.toml"))
        .unwrap();
    let id = game
        .spawn("demo:target_dummy", WorldPosition { x: 0.0, y: 0.0 })
        .unwrap();
    game.set_direction(id, 0.0, 0.0).unwrap();
    (game, id, LuaRuntime::new().unwrap())
}

#[test]
fn lifecycle_hooks_fire_once_and_update_each_tick() {
    let (mut game, id, lua) = world();
    lua.run(&format!(
        r#"
        spawned = 0
        updated = 0
        engine.bind_behavior({}, {{
            on_spawn = function(ctx)
                assert(ctx.id == {})
                spawned = spawned + 1
            end,
            on_update = function(ctx)
                assert(ctx.dt > 0)
                updated = updated + 1
            end,
        }})
    "#,
        id.0, id.0
    ))
    .unwrap();
    game.step_scripted(&lua).unwrap();
    game.step_scripted(&lua).unwrap();
    lua.run("assert(spawned == 1 and updated == 2)").unwrap();
}

#[test]
fn commands_from_hooks_are_deferred_until_after_simulation() {
    let (mut game, id, lua) = world();
    lua.run(&format!(
        r#"
        engine.bind_behavior({}, {{
            on_update = function(ctx)
                engine.deal_damage(ctx.id, 5)
            end,
        }})
    "#,
        id.0
    ))
    .unwrap();
    let before = game.health(id).unwrap();
    game.step_scripted(&lua).unwrap();
    assert_eq!(game.health(id), Some(before - 5.0));
    game.step_scripted(&lua).unwrap();
    assert_eq!(game.health(id), Some(before - 10.0));
}

#[test]
fn despawn_hook_runs_and_is_detached() {
    let (mut game, id, lua) = world();
    lua.run(&format!(
        r#"
        gone = 0
        engine.bind_behavior({}, {{
            on_despawn = function(ctx) gone = gone + 1 end,
        }})
    "#,
        id.0
    ))
    .unwrap();
    game.dispatch_script_events(&lua).unwrap(); // consume initial Spawned
    game.despawn(id).unwrap();
    game.dispatch_script_events(&lua).unwrap();
    game.dispatch_script_events(&lua).unwrap();
    lua.run("assert(gone == 1)").unwrap();
}

#[test]
fn hook_failure_restores_event_batch_and_drops_queued_commands() {
    let (mut game, id, lua) = world();
    lua.run(&format!(
        r#"
        engine.bind_behavior({}, {{
            on_spawn = function(ctx)
                engine.deal_damage(ctx.id, 10)
                error("expected lifecycle error")
            end,
        }})
    "#,
        id.0
    ))
    .unwrap();
    let before = game.health(id).unwrap();
    let err = game.dispatch_script_events(&lua).unwrap_err().to_string();
    assert!(err.contains("expected lifecycle error"), "{err}");
    assert_eq!(game.health(id), Some(before));
    assert!(lua.take_commands().unwrap().is_empty());
    assert!(game.drain_events().iter().any(|ev| matches!(ev,
        pvz2_engine::foundation::GameEvent::Spawned(spawned) if *spawned == id
    )));
}

#[test]
fn behaviors_require_a_callback_and_valid_object_id() {
    let lua = LuaRuntime::new().unwrap();
    assert!(lua.run("engine.bind_behavior(42, {})").is_err());
    assert!(
        lua.run("engine.bind_behavior(0, {on_update=function() end})")
            .is_err()
    );
    lua.run("engine.bind_behavior(42, {on_update=function() end}); engine.unbind_behavior(42)")
        .unwrap();
}

#[test]
fn dispatch_only_events_does_not_trigger_update() {
    let (mut game, id, lua) = world();
    lua.run(&format!(
        r#"updates = 0
        engine.bind_behavior({}, {{
            on_update = function() updates = updates + 1 end
        }})"#,
        id.0
    ))
    .unwrap();
    game.dispatch_script_events(&lua).unwrap();
    lua.run("assert(updates == 0)").unwrap();
    game.step_scripted(&lua).unwrap();
    lua.run("assert(updates == 1)").unwrap();
}

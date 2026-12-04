//! pre20: failures are quarantined per entity, preserving successful commands.
use pvz2_engine::{Game, GameTick, WorldPosition, scripting::LuaRuntime};

fn game() -> Game {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml")).unwrap();
    game
}

#[test]
fn faulty_hook_is_quarantined_and_successful_entity_continues() {
    let mut game = game();
    let lua = LuaRuntime::new().unwrap();
    let bad = game.spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    let good = game.spawn("base:peashooter", WorldPosition { x: 50.0, y: 0.0 }).unwrap();
    lua.run(&format!(r#"
        engine.bind_behavior({}, {{on_update = function(ctx)
            engine.set_damage(ctx.id, 777)
            error("intentional fault")
        end}})
        engine.bind_behavior({}, {{on_update = function(ctx)
            engine.set_damage(ctx.id, 23)
        end}})
    "#, bad.0, good.0)).unwrap();
    let faults = game.step_scripted_resilient(&lua).unwrap();
    assert_eq!(faults.len(), 1);
    assert_eq!(faults[0].object, bad);
    assert_eq!(faults[0].hook, "on_update");
    assert!(faults[0].message.contains("intentional fault"));
    assert_ne!(game.attack_damage(bad), Some(777.0));
    assert_eq!(game.attack_damage(good), Some(23.0));
    assert!(game.step_scripted_resilient(&lua).unwrap().is_empty());
}

#[test]
fn previously_queued_commands_survive_later_script_failure() {
    let mut game = game();
    let lua = LuaRuntime::new().unwrap();
    let good = game.spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    let bad = game.spawn("base:peashooter", WorldPosition { x: 50.0, y: 0.0 }).unwrap();
    lua.run(&format!(r#"
        engine.bind_behavior({}, {{on_update = function(ctx)
            engine.set_damage(ctx.id, 41)
        end}})
        engine.bind_behavior({}, {{on_update = function(ctx)
            engine.set_damage(ctx.id, 999)
            error("later fault")
        end}})
    "#, good.0, bad.0)).unwrap();
    let faults = game.step_scripted_resilient(&lua).unwrap();
    assert_eq!(faults.len(), 1);
    assert_eq!(game.attack_damage(good), Some(41.0));
    assert_ne!(game.attack_damage(bad), Some(999.0));
}

#[test]
fn strict_mode_still_aborts_on_callback_error() {
    let mut game = game();
    let lua = LuaRuntime::new().unwrap();
    let bad = game.spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    lua.run(&format!("engine.bind_behavior({}, {{on_update = function() error('strict') end}})", bad.0)).unwrap();
    assert!(game.step_scripted(&lua).is_err());
}

#[test]
fn on_spawn_failure_detaches_behavior_before_update() {
    let mut game = game();
    let lua = LuaRuntime::new().unwrap();
    let bad = game.spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    lua.run(&format!(r#"
        engine.bind_behavior({}, {{
            on_spawn = function(ctx)
                engine.set_damage(ctx.id, 900)
                error("spawn failed")
            end,
            on_update = function(ctx)
                engine.set_damage(ctx.id, 901)
            end
        }})
    "#, bad.0)).unwrap();
    let faults = game.step_scripted_resilient(&lua).unwrap();
    assert_eq!(faults.len(), 1);
    assert_eq!(faults[0].hook, "on_spawn");
    assert_ne!(game.attack_damage(bad), Some(900.0));
    assert_ne!(game.attack_damage(bad), Some(901.0));
    assert!(game.step_scripted_resilient(&lua).unwrap().is_empty());
}

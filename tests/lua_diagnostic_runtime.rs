//! pre21: isolate global subscriptions, factory faults, and entity behaviors.
use pvz2_engine::{Game, GameTick, WorldPosition, scripting::LuaRuntime};
use std::{fs, path::Path};

fn game() -> Game {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml")).unwrap();
    game
}

#[test]
fn global_listener_fault_drops_only_its_commands() {
    let mut game = game();
    let lua = LuaRuntime::new().unwrap();
    lua.run(r#"
        engine.on('spawned', function(e)
            engine.set_damage(e.object, 777)
            error('broken global listener')
        end)
        engine.on('spawned', function(e)
            engine.set_damage(e.object, 42)
        end)
    "#).unwrap();
    let id = game.spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    let report = game.dispatch_script_events_diagnostic(&lua, false).unwrap();
    assert_eq!(report.runtime_faults.len(), 1);
    assert_eq!(report.runtime_faults[0].scope, "global_event");
    assert!(report.runtime_faults[0].message.contains("broken global listener"));
    assert_eq!(game.attack_damage(id), Some(42.0));

    // A failed subscription has been disabled; the healthy one remains.
    let next = game.spawn("base:peashooter", WorldPosition { x: 50.0, y: 0.0 }).unwrap();
    let report = game.dispatch_script_events_diagnostic(&lua, false).unwrap();
    assert!(report.is_empty());
    assert_eq!(game.attack_damage(next), Some(42.0));
}

#[test]
fn successful_callbacks_before_and_after_failure_are_preserved() {
    let mut game = game();
    let lua = LuaRuntime::new().unwrap();
    lua.run(r#"
        engine.on('spawned', function(e) engine.set_faction(e.object, 'zombies') end)
        engine.on('spawned', function(e)
            engine.set_faction(e.object, 'bad')
            error('global rollback')
        end)
        engine.on('spawned', function(e) engine.set_damage(e.object, 66) end)
    "#).unwrap();
    let id = game.spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    let report = game.dispatch_script_events_diagnostic(&lua, false).unwrap();
    assert_eq!(report.runtime_faults.len(), 1);
    assert_eq!(game.faction(id).as_deref(), Some("zombies"));
    assert_eq!(game.attack_damage(id), Some(66.0));
}

#[test]
fn failing_factory_does_not_block_other_entities() {
    let mut game = game();
    let lua = LuaRuntime::new().unwrap();
    let dir = std::env::temp_dir().join(format!("veles_pre21_factory_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let script = dir.join("factory.lua");
    fs::write(&script, r#"
        return function(id)
            if id == 1 then
                engine.set_damage(id, 999)
                error('factory failed')
            end
            return { on_update = function(ctx)
                engine.set_damage(ctx.id, 35)
            end }
        end
    "#).unwrap();
    lua.register_project_script("base:peashooter", &dir, Path::new("factory.lua")).unwrap();
    let bad = game.spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    let good = game.spawn("base:peashooter", WorldPosition { x: 50.0, y: 0.0 }).unwrap();
    assert_eq!(bad.0, 1);
    let report = game.step_scripted_diagnostic(&lua).unwrap();
    assert_eq!(report.runtime_faults.len(), 1);
    assert_eq!(report.runtime_faults[0].scope, "factory");
    assert_eq!(report.runtime_faults[0].object, Some(bad));
    assert_ne!(game.attack_damage(bad), Some(999.0));
    assert_eq!(game.attack_damage(good), Some(35.0));
    let _ = fs::remove_file(script);
    let _ = fs::remove_dir(dir);
}

#[test]
fn old_strict_dispatch_still_errors() {
    let mut game = game();
    let lua = LuaRuntime::new().unwrap();
    lua.run("engine.on('spawned', function() error('strict listener') end)").unwrap();
    game.spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    assert!(game.dispatch_script_events(&lua).is_err());
}

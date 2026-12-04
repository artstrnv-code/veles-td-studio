//! Regression coverage for scene transactions, lifecycle, fixed ticks and Lua.
use pvz2_engine::{Game, GameApi, GameTick, WorldPosition,
    foundation::GameEvent, scenes::{SceneCommand, SceneStatus}, scripting::LuaRuntime};

const ACTOR: &str = r#"
id = "demo:actor"
[stats]
hp = 10.0
speed = 2.0
"#;
const SCENE: &str = r#"
id = "arena"
[[objects]]
definition = "demo:actor"
x = 1.0
y = 2.0
[[waves]]
at_seconds = 1.0
[[waves.spawns]]
definition = "demo:actor"
x = 10.0
y = 0.0
[flags]
cleared = false
[resources.energy]
initial = 10
capacity = 30
[timers.pulse]
seconds = 1.0
repeat = true
[rules]
victory = [[{kind = "flag", key = "cleared", value = true}, {kind = "resource_at_least", key = "energy", amount = 15}]]
defeat = [[{kind = "elapsed_ticks", at_least = 200}]]
"#;
fn game(tick: GameTick) -> Game {
    let mut g = Game::new(tick);
    g.definitions.add_toml(ACTOR).unwrap();
    g
}
fn loaded(tick: GameTick) -> Game {
    let mut g = game(tick); g.load_scene_toml(SCENE).unwrap(); g
}
fn spawned(events: Vec<GameEvent>) -> Vec<pvz2_engine::api::ObjectId> {
    events.into_iter().filter_map(|e| if let GameEvent::Spawned(id) = e { Some(id) } else { None }).collect()
}
fn apply_lua(g: &mut Game, lua: &LuaRuntime) {
    let mut api = GameApi::default();
    for command in lua.take_commands().unwrap() { api.push(command); }
    g.apply(&mut api).unwrap();
}

#[test]
fn invalid_scene_is_non_destructive_and_restart_clears_state() {
    let mut g = loaded(GameTick::Hz30);
    let old = spawned(g.drain_events())[0];
    g.step().unwrap();
    g.apply_scene_command(SceneCommand::CreditResource { key: "energy".into(), amount: 12 }).unwrap();
    let invalid = SCENE.replace("demo:actor", "missing:actor");
    assert!(g.load_scene_toml(&invalid).is_err());
    assert!(g.contains(old));
    assert_eq!(g.tick_index(), 1);
    assert_eq!(g.scene().resources().balance("energy").unwrap().amount, 22);
    g.restart_scene().unwrap();
    assert!(!g.contains(old));
    assert_eq!(g.tick_index(), 0);
    assert_eq!(g.entity_count(), 1);
    assert_eq!(g.scene().resources().balance("energy").unwrap().amount, 10);
    assert_eq!(g.scene().timers().state("pulse").unwrap().remaining, 30);
    assert_eq!(g.level_pending_spawns(), Some(1));
    let events = g.drain_events();
    assert_eq!(events[0], GameEvent::SceneLoaded { scene: "arena".into() });
    assert!(spawned(events)[0].0 > old.0);
}

#[test]
fn pause_freezes_wave_timer_and_world_at_both_rates() {
    for tick in [GameTick::Hz30, GameTick::Hz60] {
        let mut g = loaded(tick);
        let id = spawned(g.drain_events())[0];
        g.set_direction(id, 1., 0.).unwrap();
        g.advance_seconds(0.5, tick.hertz()).unwrap();
        let x = g.position(id).unwrap().x;
        g.apply_scene_command(SceneCommand::Pause(true)).unwrap();
        assert_eq!(g.advance_seconds(30., 1000).unwrap(), 0);
        g.step().unwrap();
        assert_eq!(g.position(id).unwrap().x, x);
        assert_eq!(g.scene().ticks(), u64::from(tick.hertz()/2));
        assert_eq!(g.scene().timers().state("pulse").unwrap().remaining, u64::from(tick.hertz()/2));
        assert_eq!(g.level_pending_spawns(), Some(1));
        g.apply_scene_command(SceneCommand::Pause(false)).unwrap();
        assert_eq!(g.advance_seconds(0., 1000).unwrap(), 0);
        g.advance_seconds(0.5, tick.hertz()).unwrap();
        assert_eq!(g.level_pending_spawns(), Some(0));
        assert!(g.drain_events().contains(&GameEvent::SceneTimerElapsed { scene: "arena".into(), key: "pulse".into() }));
    }
}

#[test]
fn rule_groups_and_terminal_status() {
    let mut g = loaded(GameTick::Hz30);
    g.apply_scene_command(SceneCommand::SetFlag { key: "cleared".into(), value: true }).unwrap();
    g.step().unwrap();
    assert_eq!(g.scene().status(), SceneStatus::Running);
    g.apply_scene_command(SceneCommand::CreditResource { key: "energy".into(), amount: 5 }).unwrap();
    g.step().unwrap();
    assert_eq!(g.scene().status(), SceneStatus::Victory);
    g.apply_scene_command(SceneCommand::Pause(false)).unwrap();
    g.apply_scene_command(SceneCommand::Finish { victory: false }).unwrap();
    assert_eq!(g.scene().status(), SceneStatus::Victory);
    assert_eq!(g.advance_seconds(10., 100).unwrap(), 0);
    assert_eq!(g.tick_index(), 2);
}

#[test]
fn simultaneous_rules_prioritize_defeat_and_empty_group_rejected() {
    let mut g = game(GameTick::Hz30);
    g.load_scene_toml("id='tie'\n[rules]\nvictory=[[{kind='elapsed_ticks', at_least=1}]]\ndefeat=[[{kind='elapsed_ticks', at_least=1}]]").unwrap();
    assert!(g.load_scene_toml("id='invalid'\n[rules]\nvictory=[[]]").is_err());
    g.step().unwrap();
    assert_eq!(g.scene().status(), SceneStatus::Defeat);
}

#[test]
fn scene_commands_and_lua_events_use_same_queue() {
    let mut g = loaded(GameTick::Hz30);
    let lua = LuaRuntime::new().unwrap();
    lua.sync_scene(&g).unwrap();
    lua.run(r#"
        assert(engine.scene_state.resources.energy.amount == 10)
        engine.scene_state.resources.energy.amount = 999 -- detached snapshot
        engine.scene_start_timer('reward', 0.01, false)
        engine.on('scene_timer_elapsed', function(e)
            if e.key == 'reward' then
                assert(e.scene == 'arena')
                assert(engine.scene_state.timers.reward == nil)
                engine.scene_credit('energy', 5)
                engine.scene_set_flag('cleared', true)
            end
        end)
    "#).unwrap();
    apply_lua(&mut g, &lua);
    assert_eq!(g.scene().resources().balance("energy").unwrap().amount, 10);
    g.step_scripted(&lua).unwrap();
    assert_eq!(g.scene().resources().balance("energy").unwrap().amount, 15);
    assert_eq!(g.scene().status(), SceneStatus::Running);
    g.step_scripted(&lua).unwrap();
    assert_eq!(g.scene().status(), SceneStatus::Victory);
}

#[test]
fn paused_scripted_step_does_not_run_updates() {
    let mut g = game(GameTick::Hz30);
    let id = g.spawn("demo:actor", WorldPosition { x: 0., y: 0. }).unwrap();
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!("updates=0; engine.bind_behavior({}, {{on_update=function() updates=updates+1 end}})", id.0)).unwrap();
    g.step_scripted(&lua).unwrap();
    g.apply_scene_command(SceneCommand::Pause(true)).unwrap();
    g.step_scripted(&lua).unwrap();
    lua.run("assert(updates == 1)").unwrap();
    lua.run("engine.scene_pause(false)").unwrap();
    apply_lua(&mut g, &lua);
    g.step_scripted(&lua).unwrap();
    lua.run("assert(updates == 2)").unwrap();
}

#[test]
fn failed_lua_callback_discards_scene_commands() {
    let mut g = loaded(GameTick::Hz30);
    let lua = LuaRuntime::new().unwrap();
    lua.run("engine.on('scene_loaded', function() engine.scene_credit('energy', 10); error('test failure') end)").unwrap();
    assert!(g.dispatch_script_events(&lua).is_err());
    assert_eq!(g.scene().resources().balance("energy").unwrap().amount, 10);
    assert!(lua.take_commands().unwrap().is_empty());
}

#[test]
fn insufficient_resources_and_timer_control_are_safe() {
    let mut g = loaded(GameTick::Hz30);
    assert!(g.apply_scene_command(SceneCommand::SpendResource { key: "energy".into(), amount: 11 }).is_err());
    assert_eq!(g.scene().resources().balance("energy").unwrap().amount, 10);
    g.apply_scene_command(SceneCommand::PauseTimer { key: "pulse".into(), paused: true }).unwrap();
    g.step().unwrap();
    assert_eq!(g.scene().timers().state("pulse").unwrap().remaining, 30);
    g.apply_scene_command(SceneCommand::PauseTimer { key: "pulse".into(), paused: false }).unwrap();
    g.step().unwrap();
    assert_eq!(g.scene().timers().state("pulse").unwrap().remaining, 29);
    g.apply_scene_command(SceneCommand::RestartTimer { key: "pulse".into() }).unwrap();
    assert_eq!(g.scene().timers().state("pulse").unwrap().remaining, 30);
    g.apply_scene_command(SceneCommand::CancelTimer { key: "pulse".into() }).unwrap();
    assert!(g.scene().timers().state("pulse").is_none());
}

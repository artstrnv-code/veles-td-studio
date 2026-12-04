//! Runs without graphics, the TD toolkit or the legacy PvZ project.
use pvz2_engine::prelude::*;
use std::path::Path;

const ACTOR: &str = "id = 'test:actor'\nfaction = 'neutral'\n[stats]\nhp = 10.0\n";
fn world() -> Game {
    let mut game = Game::new_neutral(GameTick::Hz30);
    game.definitions.add_toml(ACTOR).unwrap();
    game.spawn("test:actor", WorldPosition {x: 0., y: 0.}).unwrap();
    game
}

#[test]
fn profiling_is_optional_and_does_not_change_checkpoints() {
    let mut a = world();
    let mut b = Game::from_checkpoint(&a.save_checkpoint().unwrap()).unwrap();
    assert!(a.profile_report().is_none());
    b.set_profiling(true);
    for _ in 0..3 { a.step().unwrap(); b.step().unwrap(); }
    assert_eq!(a.save_checkpoint().unwrap(), b.save_checkpoint().unwrap());
    let report = b.profile_report().unwrap();
    assert_eq!((report.core_calls, report.advanced_calls, report.core_errors), (3, 3, 0));
    for stage in [TickStage::Core, TickStage::Preparation, TickStage::Movement, TickStage::Status,
        TickStage::Combat, TickStage::Collision, TickStage::Animation, TickStage::SceneRules] {
        assert_eq!(report.stages[&stage].samples, 3);
    }
    assert!(!report.stages.contains_key(&TickStage::LuaDispatch));
    b.set_profiling(false);
    assert!(b.profile_report().is_none());
}

#[test]
fn idle_and_fatal_lua_calls_are_distinguished() {
    let mut game = world();
    let lua = LuaRuntime::new().unwrap();
    game.set_profiling(true);
    game.apply_scene_command(SceneCommand::Pause(true)).unwrap();
    game.step().unwrap();
    assert_eq!(game.tick_index(), 0);
    assert_eq!(game.profile_report().unwrap().idle_calls, 1);
    assert!(!game.profile_report().unwrap().stages.contains_key(&TickStage::Movement));
    game.apply_scene_command(SceneCommand::Pause(false)).unwrap();
    lua.run("engine.on('spawned', function() error('broken') end)").unwrap();
    assert!(game.step_scripted(&lua).is_err());
    let report = game.profile_report().unwrap();
    assert_eq!((report.core_calls, report.advanced_calls, report.lua_errors), (2, 1, 1));
    assert_eq!(report.stages[&TickStage::LuaDispatch].samples, 1);
}

#[test]
fn quarantined_fault_is_reported_without_fatal_dispatch_error() {
    let mut game = world();
    let lua = LuaRuntime::new().unwrap();
    game.set_profiling(true);
    lua.run("engine.on('spawned', function() error('broken') end)").unwrap();
    let diagnostic = game.step_scripted_diagnostic(&lua).unwrap();
    assert_eq!(diagnostic.runtime_faults.len(), 1);
    let profile = game.profile_report().unwrap();
    assert_eq!((profile.lua_faults, profile.lua_errors), (1, 0));
}

#[test]
fn read_only_snapshots_are_sorted_and_include_dead_objects() {
    let mut game = world();
    let first = game.active_objects()[0];
    let second = game.spawn("test:actor", WorldPosition {x: 5., y: 0.}).unwrap();
    let mut api = GameApi::default();
    api.deal_damage(first, 10.).unwrap();
    game.apply(&mut api).unwrap();
    let before = game.save_checkpoint().unwrap();
    let snapshot = game.runtime_snapshot();
    assert_eq!((snapshot.objects, snapshot.active_objects, snapshot.dead_objects), (2, 1, 1));
    let objects = game.object_snapshots();
    assert_eq!(objects.iter().map(|o| o.id).collect::<Vec<_>>(), vec![first, second]);
    assert_eq!(objects[0].lifecycle, LifecycleState::Dead);
    assert!(game.object_snapshot(ObjectId(999)).is_none());
    assert_eq!(before, game.save_checkpoint().unwrap());
}

#[test]
fn profile_window_resets_only_after_successful_world_replacement() {
    let mut game = world();
    game.set_profiling(true);
    game.step().unwrap();
    assert!(game.restore_checkpoint("bad json").is_err());
    assert_eq!(game.profile_report().unwrap().core_calls, 1);
    let save = game.save_checkpoint().unwrap();
    game.restore_checkpoint(&save).unwrap();
    assert_eq!(game.profile_report().unwrap().core_calls, 0);
    game.step().unwrap();
    game.load_scene_toml("id = 'new'").unwrap();
    assert_eq!(game.profile_report().unwrap().core_calls, 0);
    game.step().unwrap();
    game.reset_profile();
    assert_eq!(game.profile_report().unwrap().core_calls, 0);
}

#[test]
fn project_host_api_load_step_snapshot_reload() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/neutral_demo");
    let mut project = ProjectRuntime::load(root).unwrap();
    project.game.set_profiling(true);
    assert!(project.step_diagnostic().unwrap().is_empty());
    assert_eq!(project.snapshot().tick, 1);
    assert_eq!(project.game.profile_report().unwrap().stages[&TickStage::LuaDispatch].samples, 1);
    project.reload().unwrap();
    assert_eq!(project.snapshot().tick, 0);
    assert_eq!(project.game.profile_report().unwrap().core_calls, 0);
    assert_eq!(HOST_API_VERSION, 1);
}

#[test]
fn cli_json_reports_actual_tick_counts_and_rejects_bad_arguments() {
    use std::process::Command;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/neutral_demo");
    let output = Command::new(env!("CARGO_BIN_EXE_pvz2-engine"))
        .arg("--project").arg(&root).args(["--ticks", "3", "--profile-json"])
        .output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["snapshot"]["tick"], 3);
    assert_eq!(value["profile"]["advanced_calls"], 3);
    assert_eq!(value["profile"]["stages"]["lua_dispatch"]["samples"], 3);
    let bad = Command::new(env!("CARGO_BIN_EXE_pvz2-engine"))
        .arg("--project").arg(root).args(["--ticks", "1", "--ticks", "2"])
        .output().unwrap();
    assert!(!bad.status.success());
}

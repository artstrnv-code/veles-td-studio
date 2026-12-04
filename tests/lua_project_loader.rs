//! pre19: script paths are project-local and factories have per-object state.
use pvz2_engine::{Game, GameTick, WorldPosition, scripting::LuaRuntime};
use std::{fs, path::{Path, PathBuf}, sync::atomic::{AtomicUsize, Ordering}};

fn root() -> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")) }
fn load() -> (Game, LuaRuntime) {
    let mut game = Game::new(GameTick::Hz30);
    let lua = LuaRuntime::new().unwrap();
    lua.load_project_definition(&mut game, root(), Path::new("content/examples/scripted_dummy.toml")).unwrap();
    (game, lua)
}

#[test]
fn project_toml_binds_behavior_automatically() {
    let (mut game, lua) = load();
    let id = game.spawn("demo:scripted_dummy", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    game.step_scripted(&lua).unwrap();
    // on_spawn queued a faction change; on_update runs on the first tick.
    assert_eq!(game.faction(id).as_deref(), Some("plants"));
    game.step_scripted(&lua).unwrap();
    // The Lua instance has executed exactly two updates.
    assert_eq!(game.attack_damage(id), Some(2.0));
    assert_eq!(game.definition_id_of(id), Some("demo:scripted_dummy"));
}

#[test]
fn factory_creates_independent_state_for_each_spawn() {
    let (mut game, lua) = load();
    let a = game.spawn("demo:scripted_dummy", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    game.step_scripted(&lua).unwrap();
    let b = game.spawn("demo:scripted_dummy", WorldPosition { x: 0.0, y: 40.0 }).unwrap();
    game.step_scripted(&lua).unwrap();
    // A has run twice, B only once. Each has a separate Lua counter.
    assert_eq!(game.attack_damage(a), Some(2.0));
    assert_eq!(game.attack_damage(b), Some(1.0));
    game.step_scripted(&lua).unwrap();
    assert_eq!(game.attack_damage(a), Some(3.0));
    assert_eq!(game.attack_damage(b), Some(2.0));
    lua.run("assert(engine._behaviors[1] ~= engine._behaviors[2])").unwrap();
}

#[test]
fn manual_binding_takes_priority_over_default() {
    let (mut game, lua) = load();
    let id = game.spawn("demo:scripted_dummy", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    lua.run(&format!("engine.bind_behavior({}, {{on_spawn = function(ctx) engine.set_faction(ctx.id, 'zombies') end}})", id.0)).unwrap();
    game.dispatch_script_events(&lua).unwrap();
    assert_eq!(game.faction(id).as_deref(), Some("zombies"));
}

#[test]
fn missing_script_rejects_definition_before_registry_change() {
    let dir = TempRoot::new();
    fs::create_dir_all(dir.path.join("content")).unwrap();
    fs::write(dir.path.join("content/actor.toml"), r#"
        id = "demo:missing_script"
        script = "scripts/nope.lua"
        [stats]
        hp = 5.0
    "#).unwrap();
    let (mut game, lua) = (Game::new(GameTick::Hz30), LuaRuntime::new().unwrap());
    assert!(lua.load_project_definition(&mut game, &dir.path, Path::new("content/actor.toml")).is_err());
    assert!(game.definitions.key("demo:missing_script").is_none());
}

#[test]
fn absolute_and_traversal_paths_are_rejected() {
    let (mut game, lua) = (Game::new(GameTick::Hz30), LuaRuntime::new().unwrap());
    assert!(lua.load_project_definition(&mut game, root(), Path::new("../outside.toml")).is_err());
    assert!(lua.load_project_definition(&mut game, root(), root().join("content/peashooter.toml").as_path()).is_err());
    assert!(lua.register_project_script("x", root(), Path::new("../outside.lua")).is_err());
}

#[test]
fn loader_rejects_invalid_lua_factory() {
    let dir = TempRoot::new();
    fs::create_dir_all(dir.path.join("scripts")).unwrap();
    fs::write(dir.path.join("entity.toml"), r#"
        id = "demo:broken"
        script = "scripts/broken.lua"
        [stats]
        hp = 5.0
    "#).unwrap();
    fs::write(dir.path.join("scripts/broken.lua"), "return 5").unwrap();
    let (mut game, lua) = (Game::new(GameTick::Hz30), LuaRuntime::new().unwrap());
    assert!(lua.load_project_definition(&mut game, &dir.path, Path::new("entity.toml")).is_err());
    assert!(game.definitions.key("demo:broken").is_none());
}

#[test]
fn object_deletion_cleans_up_auto_registered_behavior() {
    let (mut game, lua) = load();
    let id = game.spawn("demo:scripted_dummy", WorldPosition { x: 0.0, y: 0.0 }).unwrap();
    game.dispatch_script_events(&lua).unwrap();
    game.despawn(id).unwrap();
    game.dispatch_script_events(&lua).unwrap();
    lua.run(&format!("assert(engine._behaviors[{}] == nil)", id.0)).unwrap();
}

static TEMP_SEQUENCE: AtomicUsize = AtomicUsize::new(0);
struct TempRoot { path: PathBuf }
impl TempRoot {
    fn new() -> Self {
        let serial = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("veles_pre19_{}_{}", std::process::id(), serial));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.path); }
}

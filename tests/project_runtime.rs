//! These tests also run with --no-default-features and no PvZ project present.
use pvz2_engine::{Game, GameTick, WorldPosition, project::{ProjectManifest, ProjectRuntime}};
use serde_json::json;
use std::{fs, path::{Path, PathBuf}, sync::atomic::{AtomicUsize, Ordering}};

fn neutral_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/neutral_demo")
}
const MANIFEST: &str = r#"
format = 1
id = "test_project"
name = "Test Project"
tick_hz = 60
definitions = ["actor.toml"]
entry_scene = "scene.toml"
"#;
const ACTOR: &str = "id = 'test:actor'\nfaction = 'alpha'\n[stats]\nhp = 10.0\n";
const SCENE: &str = "id = 'start'\n[[objects]]\ndefinition = 'test:actor'\nx = 0.0\ny = 0.0\n";

static SEQUENCE: AtomicUsize = AtomicUsize::new(0);
struct TempProject(PathBuf);
impl TempProject {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("veles_pre46_{}_{}", std::process::id(), SEQUENCE.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        let project = Self(path);
        project.write("project.toml", MANIFEST);
        project.write("actor.toml", ACTOR);
        project.write("scene.toml", SCENE);
        project
    }
    fn write(&self, name: &str, data: &str) { fs::write(self.0.join(name), data).unwrap(); }
}
impl Drop for TempProject { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

#[test]
fn manifest_validation_rejects_bad_versions_ticks_and_duplicate_rules() {
    assert!(ProjectManifest::from_toml(MANIFEST).is_ok());
    for (a,b) in [("format = 1", "format = 2"), ("tick_hz = 60", "tick_hz = 45"), ("[\"actor.toml\"]", "[\"actor.toml\", \"actor.toml\"]")] {
        assert!(ProjectManifest::from_toml(&MANIFEST.replace(a,b)).is_err());
    }
    let rule = "\n[[factions]]\nattacker = 'alpha'\ntarget = 'beta'\nallowed = true\n";
    assert!(ProjectManifest::from_toml(&format!("{MANIFEST}{rule}{rule}")).is_err());
}

#[test]
fn neutral_project_runs_script_and_keeps_instances_isolated() {
    let mut first = ProjectRuntime::load(neutral_root()).unwrap();
    let second = ProjectRuntime::load(neutral_root()).unwrap();
    assert_eq!(first.game.scene().id(), "counter_scene");
    let a = first.game.active_objects()[0];
    let b = second.game.active_objects()[0];
    for _ in 0..3 { first.step().unwrap(); }
    assert_eq!(first.game.script_value(Some(a), "count"), Some(&json!(3)));
    assert_eq!(second.game.script_value(Some(b), "count"), None);
    assert_eq!(first.game.tick_index(), 3);
    assert_eq!(second.game.tick_index(), 0);
    let restored = Game::from_checkpoint(&first.game.save_checkpoint().unwrap()).unwrap();
    assert_eq!(restored.script_value(Some(a), "count"), Some(&json!(3)));
    first.reload().unwrap();
    assert_eq!(first.game.tick_index(), 0);
    assert_eq!(first.game.script_value(Some(first.game.active_objects()[0]), "count"), None);
}

#[test]
fn failed_reload_keeps_live_world_and_rejects_path_escape() {
    let source = TempProject::new();
    let mut runtime = ProjectRuntime::load(&source.0).unwrap();
    assert_eq!(runtime.manifest.tick().unwrap().hertz(), 60);
    runtime.step().unwrap();
    let old = runtime.game.active_objects()[0];
    source.write("project.toml", &MANIFEST.replace("actor.toml", "../actor.toml"));
    assert!(runtime.reload().is_err());
    assert!(runtime.game.contains(old));
    assert_eq!(runtime.game.tick_index(), 1);
    source.write("project.toml", MANIFEST);
    source.write("scene.toml", &SCENE.replace("test:actor", "test:missing"));
    assert!(runtime.reload().is_err());
    assert_eq!(runtime.game.tick_index(), 1);
}

#[test]
fn project_factions_come_only_from_its_manifest() {
    let source = TempProject::new();
    source.write("actor.toml", &ACTOR.replace("alpha", "plants"));
    source.write("enemy.toml", &ACTOR.replace("test:actor", "test:enemy").replace("alpha", "zombies"));
    let manifest = MANIFEST.replace("[\"actor.toml\"]", "[\"actor.toml\", \"enemy.toml\"]");
    source.write("project.toml", &manifest);
    let mut game = ProjectRuntime::load(&source.0).unwrap().game;
    let a = game.active_objects()[0];
    let b = game.spawn("test:enemy", WorldPosition { x: 0., y: 0. }).unwrap();
    assert!(!game.can_damage(a,b).unwrap());
    source.write("project.toml", &format!("{manifest}\n[[factions]]\nattacker = 'plants'\ntarget = 'zombies'\nallowed = true\n"));
    let mut game = ProjectRuntime::load(&source.0).unwrap().game;
    let a = game.active_objects()[0];
    let b = game.spawn("test:enemy", WorldPosition { x: 0., y: 0. }).unwrap();
    assert!(game.can_damage(a,b).unwrap());
    assert!(!game.can_damage(b,a).unwrap());
}

#[test]
fn rejects_missing_and_invalid_lua_factory() {
    let source = TempProject::new();
    source.write("actor.toml", &ACTOR.replace("[stats]", "script = 'behavior.lua'\n[stats]"));
    assert!(ProjectRuntime::load(&source.0).is_err());
    source.write("behavior.lua", "return 42");
    assert!(ProjectRuntime::load(&source.0).is_err());
    source.write("behavior.lua", "engine.set_damage(1, 10); return function(id) return {} end");
    assert!(ProjectRuntime::load(&source.0).is_err());
}

#[cfg(not(feature = "pvz-demo"))]
#[test]
fn default_constructor_has_no_legacy_faction_rules_without_demo() {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(&ACTOR.replace("alpha", "plants")).unwrap();
    game.definitions.add_toml(&ACTOR.replace("test:actor", "test:enemy").replace("alpha", "zombies")).unwrap();
    let a = game.spawn("test:actor", WorldPosition {x:0., y:0.}).unwrap();
    let b = game.spawn("test:enemy", WorldPosition {x:0., y:0.}).unwrap();
    assert!(!game.can_damage(a,b).unwrap());
}

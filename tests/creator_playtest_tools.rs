//! Integration tests for the new generic spawn/input API and authored mechanics.
use pvz2_engine::{GameApi, GridPosition, LifecycleState, WorldPosition,
    creator::input::click_at, project::ProjectRuntime, scenes::{SceneCommand, SceneStatus}};
use std::path::{Path, PathBuf};
fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/pvz_playtest") }
fn load() -> ProjectRuntime { ProjectRuntime::load(root()).unwrap() }
fn point(x: f32, y: f32) -> WorldPosition { WorldPosition {x,y} }
fn amount(r: &ProjectRuntime) -> u64 { r.game.scene().resources().balance("sun").unwrap().amount }

#[test]
fn deferred_spawn_rejects_invalid_definition_and_position() {
    let mut r = load();
    let mut api = GameApi::default();
    assert!(api.spawn("sun", f32::NAN, 32.).is_err());
    api.spawn("sun", 32., 32.).unwrap();
    api.spawn("missing", 32., 32.).unwrap();
    let before = r.game.object_snapshots().len();
    assert!(r.game.apply(&mut api).is_err());
    assert_eq!(r.game.object_snapshots().len(), before);
}

#[test]
fn sun_collects_once_and_cannot_be_clicked_during_pause() {
    let mut r = load();
    let id = r.game.spawn("sun", point(100.,100.)).unwrap();
    r.step().unwrap();
    let before = amount(&r);
    r.game.apply_scene_command(SceneCommand::Pause(true)).unwrap();
    assert!(!click_at(&mut r.game,&r.lua,100.,100.,15.).unwrap());
    assert_eq!(amount(&r), before);
    r.game.apply_scene_command(SceneCommand::Pause(false)).unwrap();
    assert!(click_at(&mut r.game,&r.lua,100.,100.,15.).unwrap());
    assert_eq!(amount(&r), before+25);
    assert!(!r.game.contains(id));
    assert!(!click_at(&mut r.game,&r.lua,100.,100.,15.).unwrap());
    assert_eq!(amount(&r), before+25);
}

#[test]
fn uncollected_sun_expires_without_credit_and_duplicate_events_pay_once() {
    let mut r = load();
    let id = r.game.spawn("sun", point(100.,100.)).unwrap();
    r.step().unwrap();
    let before = amount(&r);
    for _ in 0..301 { r.step().unwrap(); }
    assert!(!r.game.contains(id));
    assert_eq!(amount(&r),before);
    let id = r.game.spawn("sun", point(100.,100.)).unwrap();
    r.step().unwrap();
    r.game.request_interaction(id,id,"click").unwrap();
    r.game.request_interaction(id,id,"click").unwrap();
    r.game.dispatch_script_events(&r.lua).unwrap();
    assert_eq!(amount(&r),before+25);
    assert!(!r.game.contains(id));
}

#[test]
fn shovel_releases_cell_without_refund() {
    let mut r = load();
    let mut inv = r.inventory().unwrap();
    for id in ["peashooter","sunflower","wallnut"] { inv.toggle(id).unwrap(); }
    inv.start().unwrap();
    let cell = GridPosition {column:2,row:2};
    let plant = inv.place(&mut r.game,"wallnut",cell).unwrap();
    let balance = amount(&r);
    // Let the plant's spawn hook finish before removing it.
    r.step().unwrap();
    assert!(inv.shovel(&mut r.game,cell).unwrap());
    assert!(!r.game.contains(plant));
    assert_eq!(amount(&r),balance);
    assert!(!inv.shovel(&mut r.game,cell).unwrap());
    assert!(r.game.placement_grid().unwrap().occupant("structures",cell).unwrap().is_none());
}

#[test]
fn mower_is_stationary_until_trigger_and_only_hits_its_lane() {
    let mut r = load();
    r.step().unwrap();
    let mower = r.game.object_snapshots().into_iter().find(|o| o.definition.as_deref()==Some("lawnmower") && o.position.unwrap().y==32.).unwrap().id;
    let x = r.game.position(mower).unwrap().x;
    for _ in 0..10 { r.step().unwrap(); }
    assert_eq!(r.game.position(mower).unwrap().x,x);
    let first = r.game.spawn("conehead",point(x+25.,32.)).unwrap();
    let other = r.game.spawn("browncoat",point(400.,96.)).unwrap();
    for _ in 0..20 { r.step().unwrap(); }
    assert_ne!(r.game.lifecycle_state(first),LifecycleState::Active);
    assert_eq!(r.game.lifecycle_state(other),LifecycleState::Active);
    assert!(r.game.position(mower).unwrap().x>x);
    for _ in 0..110 { r.step().unwrap(); }
    assert!(!r.game.contains(mower));
    let next = r.game.spawn("browncoat",point(1.,32.)).unwrap();
    for _ in 0..4 { if r.game.scene().status().finished(){break;} r.step().unwrap(); }
    assert_eq!(r.game.scene().status(),SceneStatus::Defeat);
    assert_eq!(r.game.lifecycle_state(next),LifecycleState::Active);
}

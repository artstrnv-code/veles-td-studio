//! Native integration coverage for the two new plants; no graphical host required.
use pvz2_engine::{GridPosition, WorldPosition, project::ProjectRuntime};
use std::path::Path;
fn root() -> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_playtest")) }
fn point(x: f32,y: f32) -> WorldPosition { WorldPosition{x,y} }
#[test]
fn laser_marker_damages_multiple_targets_in_one_lane() {
    let mut r=ProjectRuntime::load_with_scene(root(),None,false).unwrap();
    r.game.spawn("laser_bean",point(100.,96.)).unwrap();
    let close=r.game.spawn("browncoat",point(220.,96.)).unwrap();
    let far=r.game.spawn("conehead",point(440.,96.)).unwrap();
    let other=r.game.spawn("browncoat",point(220.,160.)).unwrap();
    for _ in 0..25 { r.step().unwrap(); }
    assert_eq!(r.game.health(close),Some(35.));
    assert_eq!(r.game.armor(far).unwrap().current,85.);
    assert_eq!(r.game.health(other),Some(75.));
}
#[test]
fn tumbleweed_launch_releases_cell_and_creates_moving_entity() {
    let mut r=ProjectRuntime::load_with_scene(root(),Some(Path::new("scenes/level_08.toml")),false).unwrap();
    let mut inv=r.inventory().unwrap();
    for id in ["tumbleweed","laser_bean","sunflower","wallnut"] {inv.toggle(id).unwrap();}
    inv.start().unwrap();
    let cell=GridPosition{column:1,row:2};
    let source=inv.place(&mut r.game,"tumbleweed",cell).unwrap();
    for _ in 0..20 {r.step().unwrap();}
    assert_eq!(r.game.placement_grid().unwrap().occupant("structures",cell).unwrap(),None);
    let bolt=r.game.object_snapshots().into_iter().find(|o|o.definition.as_deref()==Some("tumbleweed_roll")).unwrap();
    let x=bolt.position.unwrap().x;
    for _ in 0..40 {r.step().unwrap();}
    assert!(!r.game.contains(source));
    assert!(r.game.position(bolt.id).unwrap().x>x);
}
#[test]
fn new_scenes_load_with_expected_selection_and_waves() {
    for (file,pending,cards,slots) in [("scenes/level_08.toml",31,6,4),("scenes/level_09.toml",50,10,8)] {
        let r=ProjectRuntime::load_with_scene(root(),Some(Path::new(file)),false).unwrap();
        assert_eq!(r.game.level_pending_spawns(),Some(pending));
        let inv=r.inventory().unwrap();assert_eq!(inv.config.entities.len(),cards);assert_eq!(inv.slots(),slots);
    }
}

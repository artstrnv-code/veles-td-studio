//! Gameplay Pack 1: tests of authored content through the existing Core and Lua.
use pvz2_engine::{GridPosition, LifecycleState, WorldPosition, project::ProjectRuntime};
use std::path::Path;
fn root() -> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_playtest")) }
fn isolated() -> ProjectRuntime { ProjectRuntime::load_with_scene(root(), None, false).unwrap() }
fn point(x:f32,y:f32)->WorldPosition{WorldPosition{x,y}}

#[test]
fn cherry_is_timed_area_damage_and_cleans_up() {
    let mut r=isolated();
    let bomb=r.game.spawn("cherry_bomb",point(200.,160.)).unwrap();
    let close=r.game.spawn("conehead",point(250.,160.)).unwrap();
    let far=r.game.spawn("browncoat",point(500.,288.)).unwrap();
    for _ in 0..25 { r.step().unwrap(); }
    assert!(r.game.contains(bomb));
    assert_eq!(r.game.health(close),Some(75.));
    for _ in 0..10 { r.step().unwrap(); }
    assert!(!r.game.contains(bomb));
    assert_ne!(r.game.lifecycle_state(close),LifecycleState::Active);
    assert_eq!(r.game.health(far),Some(75.));
    assert!(r.game.object_snapshots().iter().any(|o|o.definition.as_deref()==Some("cherry_blast")));
    for _ in 0..25 { r.step().unwrap(); }
    assert!(!r.game.object_snapshots().iter().any(|o|o.definition.as_deref()==Some("cherry_blast")));
}
#[test]
fn mine_waits_until_armed_and_does_not_hit_adjacent_lane() {
    let mut r=isolated();
    let mine=r.game.spawn("potato_mine",point(300.,160.)).unwrap();
    for _ in 0..359 { r.step().unwrap(); }
    assert_eq!(r.game.logical_animation_state(mine),Some("idle"));
    for _ in 0..4 { r.step().unwrap(); }
    assert_eq!(r.game.logical_animation_state(mine),Some("armed"));
    let other=r.game.spawn("browncoat",point(310.,224.)).unwrap();
    let same=r.game.spawn("conehead",point(310.,160.)).unwrap();
    for _ in 0..5 { r.step().unwrap(); }
    assert!(!r.game.contains(mine));
    assert_ne!(r.game.lifecycle_state(same),LifecycleState::Active);
    assert_eq!(r.game.health(other),Some(75.));
}
#[test]
fn snow_bolt_moves_hits_armor_and_refreshes_chill() {
    let mut r=isolated();
    let victim=r.game.spawn("conehead",point(210.,160.)).unwrap();
    let other=r.game.spawn("browncoat",point(210.,224.)).unwrap();
    r.step().unwrap();
    let bolt=r.game.spawn("snow_bolt",point(150.,160.)).unwrap();
    for _ in 0..15 { r.step().unwrap(); }
    assert!(!r.game.contains(bolt));
    assert_eq!(r.game.health(victim),Some(75.));
    assert_eq!(r.game.armor(victim).unwrap().current,100.);
    let a=r.game.position(victim).unwrap().x;
    let b=r.game.position(other).unwrap().x;
    for _ in 0..30 { r.step().unwrap(); }
    let slow=a-r.game.position(victim).unwrap().x;
    let fast=b-r.game.position(other).unwrap().x;
    assert!(slow>0. && slow<fast*0.75);
    let current=r.game.position(victim).unwrap().x;
    r.game.spawn("snow_bolt",point(current-24.,160.)).unwrap();
    for _ in 0..12 { r.step().unwrap(); }
    assert_eq!(r.game.armor(victim).unwrap().current,75.);
    let until=r.game.script_value(Some(victim),"visual_highlight_until").unwrap().as_u64().unwrap();
    assert!(until>r.game.tick_index()+100);
    for _ in 0..160 { r.step().unwrap(); }
    let a=r.game.position(victim).unwrap().x;
    for _ in 0..30 { r.step().unwrap(); }
    assert!((a-r.game.position(victim).unwrap().x-15.).abs()<0.1);
}
#[test]
fn all_six_cards_can_be_selected_and_new_levels_load() {
    for (file,slots) in [("level_01.toml",3),("level_02.toml",3),("level_03.toml",6),("level_04.toml",4)] {
        let path=Path::new("scenes").join(file);
        let mut r=ProjectRuntime::load_with_scene(root(),Some(&path),false).unwrap();
        let mut inv=r.inventory().unwrap();
        assert_eq!(inv.config.entities.len(),6);
        assert_eq!(inv.slots(),slots);
        for id in ["potato_mine","cherry_bomb","snow_pea","sunflower","peashooter","wallnut"].into_iter().take(slots) {inv.toggle(id).unwrap();}
        inv.start().unwrap();
        let mine=inv.place(&mut r.game,"potato_mine",GridPosition{column:2,row:2}).unwrap();
        assert_eq!(r.game.health(mine),Some(100.));
        assert_eq!(inv.remaining("potato_mine",&r.game),450);
        r.step().unwrap();
    }
}

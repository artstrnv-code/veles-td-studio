//! Headless integration coverage of new authored content. No GUI dependency.
use pvz2_engine::{GameApi, GridPosition, WorldPosition, project::ProjectRuntime};
use std::path::Path;
fn root() -> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_playtest")) }
fn isolated() -> ProjectRuntime { ProjectRuntime::load_with_scene(root(), None, false).unwrap() }
fn point(x:f32,y:f32)->WorldPosition { WorldPosition{x,y} }
#[test]
fn new_armor_absorbs_damage_before_body() {
    for (definition, durability) in [("buckethead",250.),("brickhead",420.)] {
        let mut r=isolated();
        let id=r.game.spawn(definition,point(400.,160.)).unwrap();
        r.step().unwrap();
        assert_eq!(r.game.armor(id).unwrap().current,durability);
        let mut api=GameApi::default(); api.deal_damage(id,100.).unwrap();r.game.apply(&mut api).unwrap();
        r.step().unwrap();
        assert_eq!(r.game.armor(id).unwrap().current,durability-100.);
        assert_eq!(r.game.health(id),Some(75.));
    }
}
#[test]
fn berserker_accelerates_below_half_health() {
    let mut r=isolated();let id=r.game.spawn("berserker",point(400.,160.)).unwrap();
    r.step().unwrap();let before=r.game.position(id).unwrap().x;
    for _ in 0..30 {r.step().unwrap();}
    let normal=before-r.game.position(id).unwrap().x;
    let mut api=GameApi::default();api.deal_damage(id,100.).unwrap();r.game.apply(&mut api).unwrap();
    for _ in 0..3 {r.step().unwrap();}let before=r.game.position(id).unwrap().x;
    for _ in 0..30 {r.step().unwrap();}
    let enraged=before-r.game.position(id).unwrap().x;
    assert!(normal>0. && enraged>normal*2.);
}
#[test]
fn twin_sunflower_produces_two_collectibles() {
    let mut r=isolated();r.game.spawn("twin_sunflower",point(200.,160.)).unwrap();
    for _ in 0..152 {r.step().unwrap();}
    let suns:Vec<_>=r.game.object_snapshots().into_iter().filter(|o|o.definition.as_deref()==Some("sun")).collect();
    assert_eq!(suns.len(),2);
    let mut xs:Vec<_>=suns.iter().map(|o|o.position.unwrap().x).collect();xs.sort_by(f32::total_cmp);
    assert!((xs[1]-xs[0]-32.).abs()<0.01);
}
#[test]
fn new_levels_load_and_offer_new_plants() {
    for (name,pending,slots) in [("level_05.toml",16,6),("level_06.toml",23,6),("level_07.toml",42,8)] {
        let path=Path::new("scenes").join(name);
        let mut r=ProjectRuntime::load_with_scene(root(),Some(&path),false).unwrap();
        assert_eq!(r.game.level_pending_spawns(),Some(pending));
        let mut inv=r.inventory().unwrap();assert_eq!(inv.config.entities.len(),8);assert_eq!(inv.slots(),slots);
        for id in ["repeater","twin_sunflower","peashooter","sunflower","wallnut","snow_pea","potato_mine","cherry_bomb"].into_iter().take(slots) {inv.toggle(id).unwrap();}
        inv.start().unwrap();let id=inv.place(&mut r.game,"repeater",GridPosition{column:1,row:2}).unwrap();assert_eq!(r.game.health(id),Some(150.));
        r.step().unwrap();
    }
}

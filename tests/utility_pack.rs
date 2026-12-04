//! Integration checks for the minimal new health command and manual pointer host.
use pvz2_engine::{Game, GameApi, GameTick, GridPosition, LifecycleState, WorldPosition,
    creator::input::aim_at, project::ProjectRuntime};
use std::path::Path;

#[test]
fn health_adjustment_caps_at_max_and_does_not_revive_dead_entities() {
    let mut g=Game::new_neutral(GameTick::Hz30);
    g.definitions.add_toml("id = 'test:actor'\nfaction = 'neutral'\n[stats]\nhp = 100.0\n").unwrap();
    let actor=g.spawn("test:actor",WorldPosition{x:0.,y:0.}).unwrap();
    let mut api=GameApi::default();
    api.adjust_health(actor,-75.).unwrap();g.apply(&mut api).unwrap();
    assert_eq!(g.health(actor),Some(25.));
    api.adjust_health(actor,1000.).unwrap();g.apply(&mut api).unwrap();
    assert_eq!(g.health(actor),Some(100.));
    api.adjust_health(actor,-100.).unwrap();g.apply(&mut api).unwrap();
    assert_eq!(g.lifecycle_state(actor),LifecycleState::Dead);
    api.adjust_health(actor,50.).unwrap();g.apply(&mut api).unwrap();
    assert_eq!(g.health(actor),Some(0.));
    assert!(api.adjust_health(actor,f32::NAN).is_err());
}

fn scene(file:&str)->ProjectRuntime {
    ProjectRuntime::load_with_scene(Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/projects/pvz_playtest")),Some(Path::new(file)),false).unwrap()
}

#[test]
fn carrot_rejects_empty_cell_without_spending() {
    let mut r=scene("scenes/level_16.toml");let mut inv=r.inventory().unwrap();
    for id in ["intensivecarrot","lemonaid","cranjelly","enchantmint","containmint","wallnut","sunflower","peashooter"] {inv.toggle(id).unwrap();}
    inv.start().unwrap();let cell=GridPosition{column:2,row:2};
    let before=r.game.scene().resources().balance("sun").unwrap().amount;
    assert!(inv.place(&mut r.game,"intensivecarrot",cell).is_err());
    assert_eq!(r.game.scene().resources().balance("sun").unwrap().amount,before);
    let plant=inv.place(&mut r.game,"wallnut",cell).unwrap();r.game.dispatch_script_events(&r.lua).unwrap();
    let mut api=GameApi::default();api.deal_damage(plant,100000.).unwrap();r.game.apply(&mut api).unwrap();r.game.dispatch_script_events(&r.lua).unwrap();
    assert_eq!(r.game.script_value(None,"cell_marker_2_2").and_then(|v|v.as_str()),Some("wallnut"));
    inv.place(&mut r.game,"intensivecarrot",cell).unwrap();
    for _ in 0..90 {r.step().unwrap();}
    let revived=r.game.placement_grid().unwrap().occupant("structures",cell).unwrap().unwrap();
    assert_ne!(revived,plant);
    assert_eq!(r.game.health(revived).unwrap(),r.game.max_health(revived).unwrap()*0.5);
}

#[test]
fn manual_launcher_receives_grid_cell_and_fires_once() {
    let mut r=scene("scenes/level_17.toml");
    let cell=GridPosition{column:1,row:1};let target=GridPosition{column:6,row:2};
    let grid=r.game.placement_grid().unwrap().layout();let a=grid.center(cell).unwrap();let b=grid.center(target).unwrap();
    let id=r.game.spawn("banana",a).unwrap();r.game.dispatch_script_events(&r.lua).unwrap();
    assert!(aim_at(&mut r.game,&r.lua,a.x,a.y,20.,|_|None).unwrap());
    assert_eq!(r.game.script_value(None,"pointer_aim").and_then(|v|v.as_u64()),Some(id.0));
    assert!(aim_at(&mut r.game,&r.lua,b.x,b.y,20.,|_|None).unwrap());
    assert!(r.game.script_value(None,"pointer_aim").is_none());
    for _ in 0..30 {r.step().unwrap();}
    let rockets:Vec<_>=r.game.object_snapshots().into_iter().filter(|o|o.definition.as_deref()==Some("banana_rocket")).collect();
    assert_eq!(rockets.len(),1);
    assert!((rockets[0].position.unwrap().x-b.x).abs()<0.01);
}

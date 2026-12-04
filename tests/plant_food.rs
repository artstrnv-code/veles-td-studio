//! Native headless coverage of the generic resource interaction tool.
use pvz2_engine::{GridPosition, WorldPosition, GameApi, project::ProjectRuntime, scenes::SceneCommand};
use std::path::Path;
fn root() -> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_playtest")) }
fn cell(column:i32,row:i32)->GridPosition { GridPosition{column,row} }
fn amount(r:&ProjectRuntime)->u64 {r.game.scene().resources().balance("plant_food").unwrap().amount}
#[test]
fn food_tool_spends_only_on_valid_plant_and_grants_armor() {
    let mut r=ProjectRuntime::load(root()).unwrap();
    let mut inv=r.inventory().unwrap();
    for card in ["wallnut","sunflower","cherry_bomb"] {inv.toggle(card).unwrap();}
    inv.start().unwrap();
    assert!(!inv.use_interaction_tool(&mut r.game,&r.lua,cell(1,0)).unwrap());
    let wall=inv.place(&mut r.game,"wallnut",cell(2,2)).unwrap();
    assert_eq!(amount(&r),1);
    assert!(inv.use_interaction_tool(&mut r.game,&r.lua,cell(2,2)).unwrap());
    assert_eq!(amount(&r),0);
    assert_eq!(r.game.armor(wall).unwrap().current,1200.);
    assert!(!inv.use_interaction_tool(&mut r.game,&r.lua,cell(2,2)).unwrap());
    r.game.apply_scene_command(SceneCommand::CreditResource{key:"plant_food".into(),amount:1}).unwrap();
    assert!(!inv.use_interaction_tool(&mut r.game,&r.lua,cell(2,2)).unwrap());
    let bomb=inv.place(&mut r.game,"cherry_bomb",cell(3,2)).unwrap();
    assert!(!inv.use_interaction_tool(&mut r.game,&r.lua,cell(3,2)).unwrap());
    assert!(r.game.contains(bomb));
    assert_eq!(amount(&r),1);
}
#[test]
fn food_carrier_drops_one_collectible_and_pickup_credits_once() {
    let mut r=ProjectRuntime::load(root()).unwrap();
    let z=r.game.spawn("plant_food_carrier",WorldPosition{x:200.,y:96.}).unwrap();
    r.game.dispatch_script_events(&r.lua).unwrap();
    let mut api=GameApi::default();api.deal_damage(z,1000.).unwrap();r.game.apply(&mut api).unwrap();
    r.game.dispatch_script_events(&r.lua).unwrap();r.game.dispatch_script_events(&r.lua).unwrap();
    let food=r.game.object_snapshots().into_iter().find(|o|o.definition.as_deref()==Some("plant_food_pickup")).unwrap();
    let pos=food.position.unwrap();
    assert!(pvz2_engine::creator::input::click_at(&mut r.game,&r.lua,pos.x,pos.y,30.).unwrap());
    assert_eq!(amount(&r),2);
    assert!(!r.game.contains(food.id));
}
#[test]
fn mine_food_spawns_two_placed_armed_clones() {
    let mut r=ProjectRuntime::load(root()).unwrap();let mut inv=r.inventory().unwrap();
    for card in ["potato_mine","wallnut","sunflower"] {inv.toggle(card).unwrap();}inv.start().unwrap();
    inv.place(&mut r.game,"potato_mine",cell(2,2)).unwrap();
    assert!(inv.use_interaction_tool(&mut r.game,&r.lua,cell(2,2)).unwrap());
    let mines:Vec<_>=r.game.object_snapshots().into_iter().filter(|o|o.definition.as_deref()==Some("plant_food_mine")).collect();
    assert_eq!(mines.len(),2);
    for mine in mines {let p=mine.position.unwrap();let grid=r.game.placement_grid().unwrap();let c=grid.layout().cell_at(p.x,p.y).unwrap();assert_eq!(grid.occupant("structures",c).unwrap(),Some(mine.id));}
    r.step().unwrap();
}

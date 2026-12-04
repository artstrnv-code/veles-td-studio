//! Native regression tests for pre85. They exercise the public APIs, not ECS handles.
use pvz2_engine::{Game, GameApi, GameError, GameTick, GridPosition, WorldPosition,
    api::ObjectId, placement::{Footprint, GridLayout, PlacementCommand},
    project::ProjectRuntime, scripting::LuaRuntime};
use std::path::Path;
use serde_json::json;
fn cell(column:i32,row:i32)->GridPosition { GridPosition{column,row} }
fn pos(x:f32,y:f32)->WorldPosition { WorldPosition{x,y} }
fn world()->Game {
    let mut g=Game::new_neutral(GameTick::Hz30);
    g.definitions.add_toml("id = 'actor'\nfaction = 'red'\n[stats]\nhp = 100.0\n").unwrap();g
}
#[test]
fn deferred_commands_for_removed_handles_do_not_abort_remaining_work() {
    let mut g=world();let a=g.spawn("actor",pos(0.,0.)).unwrap();let b=g.spawn("actor",pos(20.,0.)).unwrap();
    let mut api=GameApi::default();api.despawn(a);api.despawn(a);api.set_damage(a,2.).unwrap();
    api.deal_damage(b,5.).unwrap();g.apply(&mut api).unwrap();
    assert!(!g.contains(a));assert_eq!(g.health(b),Some(95.));
    // A never-valid handle remains a preflight error, not a silent no-op.
    api.deal_damage(b,5.).unwrap();api.set_damage(ObjectId(9999),2.).unwrap();
    assert!(matches!(g.apply(&mut api),Err(GameError::UnknownEntity(9999))));
    assert_eq!(g.health(b),Some(95.));
}
#[test]
fn stale_death_hook_does_not_touch_removed_actor() {
    let mut g=world();let a=g.spawn("actor",pos(0.,0.)).unwrap();let lua=LuaRuntime::new().unwrap();
    lua.run(&format!("engine.bind_behavior({}, {{on_death=function() engine.state_set({},'dead',true) end, on_despawn=function() engine.state_set(0,'cleaned',true) end}})",a.0,a.0)).unwrap();
    g.dispatch_script_events(&lua).unwrap();
    let mut api=GameApi::default();api.deal_damage(a,1000.).unwrap();g.apply(&mut api).unwrap();
    g.despawn(a).unwrap();g.dispatch_script_events(&lua).unwrap();
    assert_eq!(g.script_value(None,"cleaned"),Some(&json!(true)));
}
#[test]
fn shift_preserves_identity_health_state_and_occupancy() {
    let mut g=world();g.configure_placement(GridLayout::new(5,5,0.,0.,64.,64.).unwrap()).unwrap();g.add_placement_layer("ground").unwrap();
    let a=g.spawn("actor",pos(160.,96.)).unwrap();let b=g.spawn("actor",pos(32.,96.)).unwrap();
    g.place_object(a,"ground",Footprint::single(cell(2,1))).unwrap();g.place_object(b,"ground",Footprint::single(cell(0,1))).unwrap();
    g.set_script_value(Some(a),"persistent",json!(true)).unwrap();let mut api=GameApi::default();api.deal_damage(a,20.).unwrap();
    api.placement(PlacementCommand::Shift{object:a,dc:-1,dr:0});g.apply(&mut api).unwrap();
    assert_eq!(g.position(a).unwrap().x,96.);assert_eq!(g.health(a),Some(80.));assert_eq!(g.script_value(Some(a),"persistent"),Some(&json!(true)));
    assert_eq!(g.placement_grid().unwrap().occupant("ground",cell(2,1)).unwrap(),None);
    assert_eq!(g.placement_grid().unwrap().occupant("ground",cell(1,1)).unwrap(),Some(a));
    assert!(!g.shift_placed_object(a,-1,0).unwrap());assert_eq!(g.position(a).unwrap().x,96.);
    let free=g.spawn("actor",pos(200.,32.)).unwrap();api.set_position(free,64.,96.).unwrap();g.apply(&mut api).unwrap();assert_eq!(g.position(free).unwrap().y,96.);
    assert!(g.set_position(a,pos(0.,0.)).is_err());
}
fn root()->&'static Path {Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/projects/pvz_playtest"))}
#[cfg(feature = "pvz-playtest-tests")]
#[test]
fn all_jurassic_levels_load_and_perfumeshroom_is_placeable() {
    for n in 25..=28 {
        let path=format!("scenes/level_{n}.toml");let mut r=ProjectRuntime::load_with_scene(root(),Some(Path::new(&path)),false).unwrap();
        let mut inv=r.inventory().unwrap();let id=inv.place(&mut r.game,"perfume_shroom",cell(2,2)).unwrap();
        for _ in 0..32 {r.step().unwrap();}
        assert!(!r.game.contains(id));
    }
}
#[cfg(feature = "pvz-playtest-tests")]
#[test]
fn hypno_planting_and_consumption_with_and_without_plant_food() {
    for powered in [false,true] {
        let mut r=ProjectRuntime::load_with_scene(root(),Some(Path::new("scenes/level_25.toml")),false).unwrap();let mut inv=r.inventory().unwrap();
        let bait=inv.place(&mut r.game,"hypnoshroom",cell(2,2)).unwrap();r.game.dispatch_script_events(&r.lua).unwrap();
        if powered { assert!(inv.use_interaction_tool(&mut r.game,&r.lua,cell(2,2)).unwrap()); }
        let zombie=r.game.spawn("browncoat",pos(180.,160.)).unwrap();
        for _ in 0..180 {r.step().unwrap();if !r.game.contains(bait) {break;}}
        assert!(!r.game.contains(bait));
        if powered {assert!(r.game.object_snapshots().iter().any(|o|o.definition.as_deref()==Some("gargantuar_ally")));}
        else {assert_eq!(r.game.faction(zombie),Some("hypnotized"));}
    }
}

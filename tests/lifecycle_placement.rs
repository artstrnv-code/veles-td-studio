//! Regression coverage for pre37–pre38 world-owned placement and lifecycle.
use pvz2_engine::{Game, GameApi, GameTick, GridPosition, LifecycleState, WorldPosition,
    api::ObjectId, foundation::{GameEvent, OnParentRemoved},
    placement::{Footprint, GridLayout, PlacementCommand}, scripting::LuaRuntime};

const DEF: &str = include_str!("../projects/pvz_demo/content/examples/target_dummy.toml");
const ACTOR: &str = "demo:target_dummy";
fn cell(column: i32, row: i32) -> GridPosition { GridPosition { column, row } }
fn single(column: i32, row: i32) -> Footprint { Footprint::single(cell(column, row)) }
fn world() -> Game {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(DEF).unwrap();
    game.configure_placement(GridLayout::new(5, 4, 0., 0., 10., 10.).unwrap()).unwrap();
    game.add_placement_layer("ground").unwrap();
    game.add_placement_layer("overlay").unwrap();
    game
}
fn actor(game: &mut Game) -> ObjectId {
    game.spawn(ACTOR, WorldPosition { x: 5., y: 5. }).unwrap()
}
fn occupant(game: &Game, layer: &str, col: i32, row: i32) -> Option<ObjectId> {
    game.placement_grid().unwrap().occupant(layer, cell(col,row)).unwrap()
}
fn kill(game: &mut Game, id: ObjectId) {
    let mut api = GameApi::default();
    api.deal_damage(id, 1000.).unwrap();
    game.apply(&mut api).unwrap();
}

#[test]
fn death_releases_footprint_and_contacts_without_despawn() {
    let mut g = world();
    let a = actor(&mut g); let b = actor(&mut g);
    g.place_object(b, "ground", Footprint { anchor: cell(0,0), width: 2, height: 2 }).unwrap();
    g.set_collider(a, 5., 5., true).unwrap();
    g.set_collider(b, 5., 5., false).unwrap();
    g.step().unwrap(); g.drain_events();
    assert_eq!(g.trigger_occupants(a), vec![b]);
    kill(&mut g,b);
    assert_eq!(g.lifecycle_state(b), LifecycleState::Dead);
    assert!(g.contains(b)); assert_eq!(g.health(b), Some(0.));
    assert_eq!(occupant(&g,"ground",1,1), None);
    assert!(g.trigger_occupants(a).is_empty());
    let events = g.drain_events();
    assert!(events.contains(&GameEvent::Died(b)));
    assert!(events.contains(&GameEvent::TriggerExit { sensor: a, other: b }));
    assert!(!events.contains(&GameEvent::Despawned(b)));
    assert!(g.place_object(b,"ground",single(0,0)).is_err());
    kill(&mut g,b);
    g.step().unwrap();
    assert!(g.drain_events().is_empty());
    g.place_object(a,"ground",single(1,1)).unwrap();
    g.despawn(b).unwrap();
    assert_eq!(g.lifecycle_state(b),LifecycleState::Missing);
    assert_eq!(g.drain_events(),vec![GameEvent::Despawned(b)]);
    assert_eq!(occupant(&g,"ground",1,1),Some(a));
}

#[test]
fn recursive_despawn_and_detach_obey_grid_ownership() {
    let mut g = world();
    let a = actor(&mut g); let b = actor(&mut g); let c = actor(&mut g);
    g.set_parent(b,Some(a)).unwrap(); g.set_parent(c,Some(b)).unwrap();
    g.place_object(a,"ground",single(0,0)).unwrap();
    g.place_object(b,"ground",single(1,0)).unwrap();
    g.place_object(c,"overlay",single(1,0)).unwrap();
    g.set_child_policy(b,OnParentRemoved::Detach).unwrap();
    g.despawn(a).unwrap();
    assert!(!g.contains(a) && !g.contains(b) && g.contains(c));
    assert_eq!(g.parent(c),None);
    assert_eq!(occupant(&g,"ground",0,0),None);
    assert_eq!(occupant(&g,"ground",1,0),None);
    assert_eq!(occupant(&g,"overlay",1,0),Some(c));
}

#[test]
fn game_api_relocation_is_atomic_and_logical_only() {
    let mut g = world(); let a = actor(&mut g); let b = actor(&mut g);
    let mut api = GameApi::default();
    api.placement(PlacementCommand::Place { object: a, layer: "ground".into(), footprint: single(0,0) });
    api.placement(PlacementCommand::Place { object: b, layer: "ground".into(), footprint: single(1,0) });
    g.apply(&mut api).unwrap();
    assert!(g.relocate_object(a,"ground",single(1,0)).is_err());
    assert_eq!(occupant(&g,"ground",0,0),Some(a));
    g.set_placement_blocked("overlay",cell(2,2),true).unwrap();
    assert!(g.relocate_object(a,"overlay",single(2,2)).is_err());
    g.relocate_object(a,"overlay",single(1,0)).unwrap();
    assert_eq!(occupant(&g,"ground",0,0),None);
    assert_eq!(occupant(&g,"overlay",1,0),Some(a));
    assert_eq!(g.position(a).unwrap().x,5.);
    assert!(g.unplace_object(a).unwrap()); assert!(!g.unplace_object(a).unwrap());
    assert!(g.contains(a));
    assert!(g.place_object(ObjectId(999),"ground",single(0,0)).is_err());
    assert!(g.configure_placement(GridLayout::new(1,1,0.,0.,1.,1.).unwrap()).is_err());
}

#[test]
fn authored_grid_is_staged_and_recreated_on_restart() {
    let mut g = world(); let old = actor(&mut g);
    let source = r#"
id = "arena"
[placement]
layers = ["ground", "overlay"]
[placement.layout]
columns = 3
rows = 4
left = 0.0
top = 0.0
cell_width = 10.0
cell_height = 10.0
"#;
    assert!(g.load_scene_toml(&source.replace("columns = 3", "columns = 0")).is_err());
    assert!(g.contains(old)); assert_eq!(g.placement_grid().unwrap().layout().columns(),5);
    g.load_scene_toml(source).unwrap();
    assert!(!g.contains(old));
    let a = actor(&mut g);
    g.place_object(a,"ground",single(0,0)).unwrap();
    g.set_placement_blocked("ground",cell(1,0),true).unwrap();
    g.restart_scene().unwrap();
    assert!(!g.contains(a));
    assert_eq!(g.placement_grid().unwrap().layout().columns(),3);
    assert_eq!(occupant(&g,"ground",0,0),None);
    assert!(!g.placement_grid().unwrap().is_blocked("ground",cell(1,0)).unwrap());
}

#[test]
fn grid_checkpoint_roundtrip_and_invalid_reference_rejected() {
    let mut g = world(); let a = actor(&mut g);
    g.place_object(a,"ground",Footprint { anchor: cell(0,0), width: 2, height: 2 }).unwrap();
    g.set_placement_blocked("overlay",cell(2,2),true).unwrap();
    let save = g.save_checkpoint().unwrap();
    let mut restored = Game::from_checkpoint(&save).unwrap();
    assert_eq!(occupant(&restored,"ground",1,1),Some(a));
    assert!(restored.placement_grid().unwrap().is_blocked("overlay",cell(2,2)).unwrap());
    let mut bad: serde_json::Value = serde_json::from_str(&save).unwrap();
    bad["placement"]["placements"][0]["object"] = 999.into();
    assert!(restored.restore_checkpoint(&bad.to_string()).is_err());
    assert_eq!(occupant(&restored,"ground",1,1),Some(a));
    kill(&mut restored,a);
    assert_eq!(occupant(&restored,"ground",1,1),None);
    let again = Game::from_checkpoint(&restored.save_checkpoint().unwrap()).unwrap();
    assert_eq!(again.lifecycle_state(a),LifecycleState::Dead);
    // A v1 Game checkpoint did not contain the grid at all.
    let mut legacy: serde_json::Value = serde_json::from_str(&save).unwrap();
    legacy["version"] = 1.into(); legacy.as_object_mut().unwrap().remove("placement");
    assert!(Game::from_checkpoint(&legacy.to_string()).unwrap().placement_grid().is_none());
}

#[test]
fn lua_placement_commands_are_deferred_and_snapshot_is_detached() {
    let mut g = Game::new(GameTick::Hz30);
    g.definitions.add_toml(DEF).unwrap(); let a = actor(&mut g);
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!(r#"
        engine.placement_configure(4, 3, 0, 0, 10, 10)
        engine.placement_add_layer('ground')
        engine.placement_block('ground', 3, 2, true)
        engine.placement_place({}, 'ground', 0, 0, 2, 1)
    "#,a.0)).unwrap();
    assert!(g.placement_grid().is_none());
    let mut api = GameApi::default(); for c in lua.take_commands().unwrap() { api.push(c); }
    g.apply(&mut api).unwrap();
    lua.sync_scene(&g).unwrap();
    lua.run(&format!(r#"
        local p = engine.scene_state.placement
        assert(p.columns == 4 and p.objects[{}].width == 2)
        assert(p.layers.ground.blocked[1].column == 3)
        p.objects[{}].column = 99
        engine.placement_relocate({}, 'ground', 1, 1, 1, 1)
        engine.placement_remove({})
    "#,a.0,a.0,a.0,a.0)).unwrap();
    assert_eq!(occupant(&g,"ground",1,0),Some(a));
    for c in lua.take_commands().unwrap() { api.push(c); }
    g.apply(&mut api).unwrap();
    assert_eq!(occupant(&g,"ground",1,0),None);
    assert_eq!(occupant(&g,"ground",1,1),None);
}

#[test]
fn lua_death_hook_runs_once_and_updates_stop_before_despawn() {
    let mut g = world(); let a = actor(&mut g);
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!(r#"
        dead, updated, removed = 0, 0, 0
        engine.bind_behavior({}, {{
            on_death = function(ctx) dead = dead + 1 end,
            on_update = function(ctx) updated = updated + 1 end,
            on_despawn = function(ctx) removed = removed + 1 end
        }})
    "#,a.0)).unwrap();
    g.step_scripted(&lua).unwrap();
    kill(&mut g,a);
    g.step_scripted(&lua).unwrap(); g.step_scripted(&lua).unwrap();
    lua.run("assert(dead == 1 and updated == 1 and removed == 0)").unwrap();
    g.despawn(a).unwrap(); g.dispatch_script_events(&lua).unwrap();
    lua.run("assert(removed == 1)").unwrap();
}

#[test]
fn stat_recalculation_uses_same_death_boundary_and_does_not_revive() {
    let mut g = world();
    g.definitions.add_toml(r#"
id = "demo:scaling_actor"
level = 2
[stats]
hp = 200.0
[formulas]
hp = "level * 100"
"#).unwrap();
    let a = g.spawn("demo:scaling_actor", WorldPosition { x: 0., y: 0. }).unwrap();
    g.place_object(a,"ground",single(0,0)).unwrap();
    let mut api = GameApi::default();
    api.deal_damage(a,150.).unwrap();
    g.apply(&mut api).unwrap();
    assert_eq!(g.health(a),Some(50.));
    g.drain_events();
    api.set_level(a,1).unwrap(); g.apply(&mut api).unwrap();
    assert_eq!(g.lifecycle_state(a),LifecycleState::Dead);
    assert_eq!(occupant(&g,"ground",0,0),None);
    assert_eq!(g.drain_events(),vec![GameEvent::Died(a)]);
    api.set_level(a,3).unwrap(); g.apply(&mut api).unwrap();
    assert_eq!(g.max_health(a),Some(300.)); assert_eq!(g.health(a),Some(0.));
    assert!(g.drain_events().is_empty());
}

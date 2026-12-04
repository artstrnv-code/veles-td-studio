//! pre39–pre40 integration: explicit interactions and persistent Lua data.
use pvz2_engine::{Game, GameApi, GameTick, WorldPosition, api::ObjectId,
    foundation::GameEvent, interactions::{InteractionCommand, InteractionOutcome as Outcome, InteractionSpec},
    scripting::LuaRuntime};
use serde_json::{Value, json};

fn world() -> Game {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/examples/target_dummy.toml")).unwrap();
    game
}
fn actor(g: &mut Game, x: f32) -> ObjectId {
    g.spawn("demo:target_dummy", WorldPosition { x, y: 0. }).unwrap()
}
fn apply_lua(g: &mut Game, lua: &LuaRuntime) {
    let mut api = GameApi::default();
    for c in lua.take_commands().unwrap() { api.push(c); }
    g.apply(&mut api).unwrap();
}
fn spec(max_distance: Option<f32>, enabled: bool) -> InteractionSpec { InteractionSpec { max_distance, enabled } }

#[test]
fn interaction_checks_range_enable_and_lifecycle() {
    let mut g = world(); let a = actor(&mut g, 0.); let b = actor(&mut g, 5.); let c = actor(&mut g, 6.);
    g.drain_events();
    assert!(g.configure_interaction(b,"use",spec(Some(f32::NAN),true)).is_err());
    assert_eq!(g.interaction_readiness(a,b,"use"),Outcome::UnknownAction);
    g.configure_interaction(b,"use",spec(Some(5.),true)).unwrap();
    assert_eq!(g.request_interaction(a,b,"use").unwrap(),Outcome::Accepted);
    assert_eq!(g.drain_events(), vec![GameEvent::Interaction { source:a,target:b,key:"use".into(),outcome:Outcome::Accepted }]);
    g.configure_interaction(c,"use",spec(Some(5.),true)).unwrap();
    assert_eq!(g.interaction_readiness(a,c,"use"),Outcome::OutOfRange);
    g.configure_interaction(c,"use",spec(None,false)).unwrap();
    assert_eq!(g.interaction_readiness(a,c,"use"),Outcome::Disabled);
    let mut api = GameApi::default(); api.deal_damage(b,1000.).unwrap(); g.apply(&mut api).unwrap();
    assert!(g.interaction_spec(b,"use").is_none());
    assert_eq!(g.request_interaction(a,b,"use").unwrap(),Outcome::InactiveTarget);
    assert_eq!(g.request_interaction(b,c,"use").unwrap(),Outcome::InactiveSource);
    assert!(g.configure_interaction(b,"use",spec(None,true)).is_err());
    g.despawn(c).unwrap(); assert!(g.interaction_spec(c,"use").is_none());
}

#[test]
fn rejected_queued_interaction_does_not_cancel_following_commands() {
    let mut g = world(); let a = actor(&mut g,0.); g.drain_events();
    let mut api = GameApi::default();
    api.interaction(InteractionCommand::Request { source:a,target:ObjectId(999),key:"use".into() }).unwrap();
    api.interaction(InteractionCommand::Configure { target:a,key:"use".into(),spec:spec(None,true) }).unwrap();
    g.apply(&mut api).unwrap();
    assert_eq!(g.drain_events(),vec![GameEvent::Interaction { source:a,target:ObjectId(999),key:"use".into(),outcome:Outcome::InactiveTarget }]);
    assert!(g.interaction_spec(a,"use").is_some());
}

#[test]
fn lua_interactions_use_deferred_events_and_project_effects() {
    let mut g = world(); let a = actor(&mut g,0.); let b = actor(&mut g,4.); g.drain_events();
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!(r#"
        engine.on('interaction', function(e)
            if e.accepted and e.key == 'use' then
                assert(e.outcome == 'accepted' and e.source == {} and e.target == {})
                engine.state_set(0, 'used', true)
            end
        end)
        engine.interaction_configure({}, 'use', 4)
        engine.interact({}, {}, 'use')
    "#,a.0,b.0,b.0,a.0,b.0)).unwrap();
    assert!(g.interaction_spec(b,"use").is_none()); apply_lua(&mut g,&lua);
    assert!(g.script_value(None,"used").is_none());
    g.dispatch_script_events(&lua).unwrap();
    assert_eq!(g.script_value(None,"used"),Some(&json!(true)));
}

#[test]
fn state_scopes_snapshot_detachment_and_cleanup() {
    let mut g = world(); let a = actor(&mut g,0.); let b = actor(&mut g,0.);
    let lua = LuaRuntime::new().unwrap();
    lua.sync_scene(&g).unwrap();
    lua.run(&format!(r#"
        engine.state_set(0,'count',3)
        engine.state_set({},'data',{{name='one', list={{1,2,3}}}})
        engine.state_set({},'data',{{name='two'}})
        assert(engine.state_get(0,'count') == nil)
    "#,a.0,b.0)).unwrap(); apply_lua(&mut g,&lua); lua.sync_scene(&g).unwrap();
    lua.run(&format!(r#"
        local data = engine.state_get({},'data')
        assert(data.name == 'one' and data.list[2] == 2)
        data.list[2] = 99
        assert(engine.state_get({},'data').list[2] == 2)
        engine.state_set(0,'count',nil)
    "#,a.0,a.0)).unwrap(); apply_lua(&mut g,&lua);
    assert_eq!(g.script_value(None,"count"),None);
    assert_eq!(g.script_value(Some(a),"data"),Some(&json!({"name":"one","list":[1,2,3]})));
    let mut api = GameApi::default(); api.deal_damage(a,1000.).unwrap(); g.apply(&mut api).unwrap();
    assert!(g.script_value(Some(a),"data").is_some());
    g.despawn(a).unwrap(); assert!(g.script_value(Some(a),"data").is_none());
    assert!(g.script_value(Some(b),"data").is_some());
    g.set_script_value(None,"reset",json!(true)).unwrap();
    g.load_scene_toml("id = 'next'").unwrap(); assert!(g.script_state().is_empty());
}

#[test]
fn invalid_lua_values_and_faulted_callbacks_do_not_commit_state() {
    let mut g = world(); let lua = LuaRuntime::new().unwrap();
    lua.run(r#"
        local t = {}; t.self = t
        assert(not pcall(engine.state_set,0,'cycle',t))
        assert(not pcall(engine.state_set,0,'nan',0/0))
        assert(not pcall(engine.state_set,0,'sparse',{[2]=3}))
        assert(not pcall(engine.state_set,0,'function',function() end))
        assert(not pcall(engine.state_set,0,'big',string.rep('x',65537)))
        engine.on('spawned',function(e)
            engine.state_set(0,'faulted',true)
            error('test rollback')
        end)
    "#).unwrap();
    assert!(lua.take_commands().unwrap().is_empty());
    actor(&mut g,0.);
    assert!(g.dispatch_script_events(&lua).is_err());
    assert!(g.script_value(None,"faulted").is_none());
    assert!(lua.take_commands().unwrap().is_empty());
}

#[test]
fn checkpoint_preserves_actions_data_and_pending_event_and_validates_refs() {
    let mut g = world(); let a = actor(&mut g,0.); let b = actor(&mut g,3.); g.drain_events();
    g.configure_interaction(b,"use",spec(Some(4.),true)).unwrap();
    g.set_script_value(None,"nested",json!({"list":[null,1],"empty":[]})).unwrap();
    g.set_script_value(Some(b),"count",json!(7)).unwrap();
    g.request_interaction(a,b,"use").unwrap();
    let save = g.save_checkpoint().unwrap(); let mut restored = Game::from_checkpoint(&save).unwrap();
    assert_eq!(restored.script_state(),g.script_state()); assert_eq!(restored.interaction_spec(b,"use"),g.interaction_spec(b,"use"));
    assert_eq!(restored.drain_events(),g.drain_events());
    let mut bad: Value = serde_json::from_str(&save).unwrap();
    bad["script_state"]["999"] = json!({"count":1}); assert!(restored.restore_checkpoint(&bad.to_string()).is_err());
    assert_eq!(restored.script_value(Some(b),"count"),Some(&json!(7)));
    let mut bad: Value = serde_json::from_str(&save).unwrap(); bad["interactions"]["999"] = json!({"use":{"enabled":true,"max_distance":null}});
    assert!(restored.restore_checkpoint(&bad.to_string()).is_err());
    // Historical v2 snapshots have neither of the new maps.
    let mut old: Value = serde_json::from_str(&save).unwrap(); old["version"]=json!(2);
    old.as_object_mut().unwrap().remove("script_state"); old.as_object_mut().unwrap().remove("interactions"); old["events"]=json!([]);
    let migrated = Game::from_checkpoint(&old.to_string()).unwrap();
    assert!(migrated.script_state().is_empty()); assert!(migrated.interaction_spec(b,"use").is_none());
    let lua=LuaRuntime::new().unwrap(); lua.sync_scene(&restored).unwrap();
    lua.run("assert(engine.state_get_json(0,'nested') == '{\"empty\":[],\"list\":[null,1]}')").unwrap();
}

#[test]
fn rebind_restored_factory_continues_saved_counter_without_spawn() {
    let mut g = world(); let a = actor(&mut g,0.);
    let setup = |lua: &LuaRuntime| lua.register_project_script("demo:target_dummy",
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
        std::path::Path::new("tests/fixtures/persistent_counter.lua")).unwrap();
    let lua = LuaRuntime::new().unwrap(); setup(&lua);
    g.step_scripted(&lua).unwrap(); g.step_scripted(&lua).unwrap();
    assert_eq!(g.script_value(Some(a),"count"),Some(&json!(2)));
    g.remove_script_value(Some(a),"spawned").unwrap();
    let mut restored = Game::from_checkpoint(&g.save_checkpoint().unwrap()).unwrap();
    let fresh = LuaRuntime::new().unwrap(); setup(&fresh); fresh.rebind_restored_behaviors(&restored).unwrap();
    assert!(fresh.take_commands().unwrap().is_empty());
    restored.step_scripted(&fresh).unwrap();
    assert_eq!(restored.script_value(Some(a),"count"),Some(&json!(3)));
    assert!(restored.script_value(Some(a),"spawned").is_none());
}

#[test]
fn json_state_retains_null_empty_array_and_removes_keys() {
    let mut g = world(); let lua = LuaRuntime::new().unwrap();
    lua.run(r#"engine.state_set_json(0,'data','{"list":[null,1],"empty":[]}')"#).unwrap();
    apply_lua(&mut g,&lua); lua.sync_scene(&g).unwrap();
    assert_eq!(g.script_value(None,"data"),Some(&json!({"list":[null,1],"empty":[]})));
    lua.run("assert(engine.state_get_json(0,'data') ~= nil); engine.state_set(0,'data',nil)").unwrap();
    apply_lua(&mut g,&lua); assert!(g.script_state().is_empty());
}

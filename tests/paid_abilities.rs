use pvz2_engine::{Game, GameTick, GameApi, WorldPosition, api::ObjectId,
    abilities::{AbilitySpec, AbilityReadiness as Ready}, foundation::GameEvent, scripting::LuaRuntime};
fn setup(tick: GameTick) -> (Game, ObjectId) {
    let mut g = Game::new(tick);
    g.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml")).unwrap();
    let id = g.spawn("base:peashooter", WorldPosition { x: 0., y: 0. }).unwrap();
    g.drain_events(); (g, id)
}
#[test]
fn aggregate_cost_and_cooldown_commit_only_on_success() {
    let (mut g, id) = setup(GameTick::Hz30);
    g.define_entity_resource(id, "mana", 10, 20).unwrap();
    g.define_entity_resource(id, "gold", 1, 20).unwrap();
    g.configure_ability_spec(id, "cast".into(), AbilitySpec { cooldown_seconds: 1., costs: vec![("mana".into(), 4), ("mana".into(), 3), ("gold".into(), 2)] }).unwrap();
    assert_eq!(g.ability_readiness(id, "cast").unwrap(), Ready::InsufficientResources);
    assert!(!g.activate_ability(id, "cast").unwrap());
    assert_eq!(g.entity_resources(id).unwrap().balance("mana").unwrap().amount, 10);
    assert_eq!(g.ability_cooldown_remaining(id, "cast"), Some(0.));
    assert!(g.drain_events().is_empty());
    g.credit_entity_resource(id, "gold", 1).unwrap();
    assert!(g.activate_ability(id, "cast").unwrap());
    assert_eq!(g.entity_resources(id).unwrap().balance("mana").unwrap().amount, 3);
    assert_eq!(g.entity_resources(id).unwrap().balance("gold").unwrap().amount, 0);
    assert_eq!(g.ability_readiness(id, "cast").unwrap(), Ready::Cooldown);
    assert!(!g.activate_ability(id, "cast").unwrap());
    assert_eq!(g.drain_events(), vec![GameEvent::AbilityActivated { object: id, key: "cast".into() }]);
}
#[test]
fn cooldown_exact_at_both_tick_rates() {
    for tick in [GameTick::Hz30, GameTick::Hz60] {
        let (mut g,id) = setup(tick);
        g.configure_ability(id, "a".into(), 1.).unwrap();
        assert!(g.activate_ability(id,"a").unwrap());
        for _ in 0..tick.hertz()-1 { g.step().unwrap(); }
        assert_eq!(g.ability_readiness(id,"a").unwrap(), Ready::Cooldown);
        g.step().unwrap();
        assert_eq!(g.ability_readiness(id,"a").unwrap(), Ready::Ready);
        assert!(g.activate_ability(id,"a").unwrap());
    }
}
#[test]
fn enable_remove_and_invalid_configuration() {
    let (mut g,id) = setup(GameTick::Hz30);
    g.configure_ability(id,"a".into(),0.).unwrap();
    g.set_ability_enabled(id,"a",false).unwrap();
    assert_eq!(g.ability_readiness(id,"a").unwrap(), Ready::Disabled);
    assert!(!g.activate_ability(id,"a").unwrap());
    assert!(g.configure_ability_spec(id,"a".into(),AbilitySpec { cooldown_seconds: 0., costs: vec![("x".into(),u64::MAX),("x".into(),1)] }).is_err());
    assert_eq!(g.ability_readiness(id,"a").unwrap(), Ready::Disabled);
    g.set_ability_enabled(id,"a",true).unwrap();
    assert!(g.activate_ability(id,"a").unwrap());
    assert!(g.remove_ability(id,"a").unwrap());
    assert_eq!(g.ability_readiness(id,"a").unwrap(), Ready::Missing);
}
#[test]
fn unknown_resource_and_isolated_banks() {
    let (mut g,id) = setup(GameTick::Hz30);
    let other = g.spawn("base:peashooter",WorldPosition{x:0.,y:0.}).unwrap();
    g.define_entity_resource(other,"mana",10,10).unwrap();
    g.configure_ability_spec(id,"a".into(),AbilitySpec { cooldown_seconds: 1., costs: vec![("mana".into(),1)] }).unwrap();
    assert!(g.activate_ability(id,"a").is_err());
    assert_eq!(g.ability_cooldown_remaining(id,"a"),Some(0.));
    assert_eq!(g.entity_resources(other).unwrap().balance("mana").unwrap().amount,10);
}
#[test]
fn lua_paid_ability_uses_same_queue() {
    let (mut g,id) = setup(GameTick::Hz30);
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!("engine.define_entity_resource({0}, 'mana', 10, 10); engine.configure_paid_ability({0}, 'a', 0, {{mana=3}}); engine.activate_ability({0}, 'a')",id.0)).unwrap();
    let mut api = GameApi::default();
    for cmd in lua.take_commands().unwrap() { api.push(cmd); }
    g.apply(&mut api).unwrap();
    assert_eq!(g.entity_resources(id).unwrap().balance("mana").unwrap().amount,7);
    assert!(g.drain_events().contains(&GameEvent::AbilityActivated { object:id,key:"a".into() }));
}
#[test]
fn fractional_cooldown_uses_nominal_fixed_tick_duration() {
    let (mut g,id) = setup(GameTick::Hz30);
    g.configure_ability(id,"a".into(),0.1).unwrap();
    g.activate_ability(id,"a").unwrap();
    for _ in 0..2 { g.step().unwrap(); }
    assert_eq!(g.ability_readiness(id,"a").unwrap(),Ready::Cooldown);
    g.step().unwrap();
    assert_eq!(g.ability_readiness(id,"a").unwrap(),Ready::Ready);
}

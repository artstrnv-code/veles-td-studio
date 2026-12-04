//! Checkpoints must continue the same simulation, not merely recreate actors.
use pvz2_engine::{Game, GameTick, WorldPosition, abilities::AbilitySpec,
    foundation::GameEvent, scenes::{SceneCommand, SceneStatus}, movement::Waypoint};

const DEF: &str = include_str!("../projects/pvz_demo/content/peashooter_formula.toml");
const ID: &str = "example:formula_peashooter";
const SCENE: &str = r#"
id = "checkpoint_arena"
[[objects]]
definition = "example:formula_peashooter"
x = 0.0
y = 0.0
[resources.energy]
initial = 20
capacity = 100
[timers.pulse]
seconds = 1.0
repeat = true
[[waves]]
at_seconds = 2.0
[[waves.spawns]]
definition = "example:formula_peashooter"
x = 50.0
y = 0.0
"#;
fn setup(tick: GameTick) -> (Game, pvz2_engine::api::ObjectId) {
    let mut g = Game::new(tick);
    g.definitions.add_toml(DEF).unwrap();
    g.load_scene_toml(SCENE).unwrap();
    let id = g.drain_events().into_iter().find_map(|e| match e { GameEvent::Spawned(id) => Some(id), _ => None }).unwrap();
    (g, id)
}

#[test]
fn mid_tick_state_continues_at_both_rates() {
    for tick in [GameTick::Hz30, GameTick::Hz60] {
        let (mut original, a) = setup(tick);
        let b = original.spawn(ID, WorldPosition { x: 3., y: 0. }).unwrap();
        original.set_parent(b, Some(a)).unwrap();
        original.set_collider(a, 10., 10., true).unwrap();
        original.set_collider(b, 5., 5., false).unwrap();
        original.define_entity_resource(a, "mana", 50, 100).unwrap();
        original.configure_ability_spec(a, "cast".into(), AbilitySpec { cooldown_seconds: 2., costs: vec![("mana".into(), 7)] }).unwrap();
        assert!(original.activate_ability(a,"cast").unwrap());
        original.equip_armor(b, "shield".into(), 10.).unwrap();
        original.apply_periodic_damage(b,None,"burn".into(),2.,3.,0.5,None).unwrap();
        original.set_path(a, vec![Waypoint { x: 100., y: 0. }], false).unwrap();
        let p = original.fire_projectile(a,(1.,0.),1.,3.,0.1,4.,None).unwrap();
        original.set_projectile_sine(p, 1., 2., 0.).unwrap();
        for _ in 0..tick.hertz()/2 { original.step().unwrap(); }
        original.sample_formula(a,"critical").unwrap();
        let mut restored = Game::from_checkpoint(&original.save_checkpoint().unwrap()).unwrap();
        assert_eq!(original.drain_events(), restored.drain_events());
        assert_eq!(restored.parent(b), Some(a));
        assert_eq!(restored.trigger_occupants(a), vec![b]);
        assert_eq!(restored.entity_resources(a).unwrap().balance("mana").unwrap().amount, 43);
        assert_eq!(restored.path_state(a), original.path_state(a));
        assert_eq!(restored.scene().timers().state("pulse"), original.scene().timers().state("pulse"));
        for _ in 0..tick.hertz()*3 {
            original.step().unwrap(); restored.step().unwrap();
            assert_eq!(original.drain_events(), restored.drain_events());
            assert_eq!(original.sample_formula(a,"critical").unwrap(), restored.sample_formula(a,"critical").unwrap());
            assert_eq!(original.health(b), restored.health(b));
            assert_eq!(original.armor(b).map(|v| v.current), restored.armor(b).map(|v| v.current));
            assert_eq!(original.ability_cooldown_remaining(a,"cast"), restored.ability_cooldown_remaining(a,"cast"));
            assert_eq!(original.position(p).map(|v| (v.x,v.y)), restored.position(p).map(|v| (v.x,v.y)));
            assert_eq!(original.level_pending_spawns(), restored.level_pending_spawns());
        }
    }
}

#[test]
fn pause_backlog_and_restart_survive() {
    let (mut original, id) = setup(GameTick::Hz30);
    original.advance_seconds(0.75, 2).unwrap();
    let mut restored = Game::from_checkpoint(&original.save_checkpoint().unwrap()).unwrap();
    assert_eq!(original.advance_seconds(0.,100).unwrap(),restored.advance_seconds(0.,100).unwrap());
    original.apply_scene_command(SceneCommand::Pause(true)).unwrap();
    restored.restore_checkpoint(&original.save_checkpoint().unwrap()).unwrap();
    assert_eq!(restored.scene().status(), SceneStatus::Paused);
    assert_eq!(restored.advance_seconds(10.,100).unwrap(),0);
    restored.restart_scene().unwrap();
    assert!(!restored.contains(id));
    assert_eq!(restored.scene().status(), SceneStatus::Running);
    assert_eq!(restored.tick_index(), 0);
    assert_eq!(restored.level_pending_spawns(),Some(1));
}

#[test]
fn failed_restore_is_non_destructive_and_checks_schema_and_ids() {
    let (mut game,id) = setup(GameTick::Hz30);
    let original = game.save_checkpoint().unwrap();
    let json: serde_json::Value = serde_json::from_str(&original).unwrap();
    let mut version = json.clone(); version["version"] = 999.into();
    let mut duplicate = json.clone();
    duplicate["objects"].as_array_mut().unwrap().push(json["objects"][0].clone());
    let mut cyclic = json.clone(); cyclic["objects"][0]["parent"] = id.0.into();
    let mut invalid_timer = json.clone(); invalid_timer["scene"]["timers"]["timers"]["pulse"]["remaining"] = 0.into();
    for input in ["invalid JSON".into(), version.to_string(), duplicate.to_string(), cyclic.to_string(), invalid_timer.to_string()] {
        assert!(game.restore_checkpoint(&input).is_err());
        assert!(game.contains(id));
        assert_eq!(game.scene().timers().state("pulse").unwrap().remaining,30);
    }
}

#[test]
fn live_definition_revision_and_random_stream_are_preserved() {
    let (mut game,id) = setup(GameTick::Hz30);
    let newer = DEF.replace("rand(int, 1, 4)","999");
    game.definitions.replace_toml(&newer).unwrap();
    let mut restored = Game::from_checkpoint(&game.save_checkpoint().unwrap()).unwrap();
    for _ in 0..20 {
        let x = game.sample_formula(id,"critical").unwrap();
        assert_eq!(x,restored.sample_formula(id,"critical").unwrap());
        assert!((1. ..=4.).contains(&x));
    }
    let fresh = restored.spawn(ID, WorldPosition { x: 0., y: 0. }).unwrap();
    assert_eq!(restored.sample_formula(fresh,"critical").unwrap(),999.);
}

#[test]
fn host_closures_are_not_silently_lost() {
    let (mut game,id) = setup(GameTick::Hz30);
    game.set_target_predicate(id, |_| true).unwrap();
    assert!(game.save_checkpoint().is_err());
    game.clear_target_predicate(id).unwrap();
    assert!(game.save_checkpoint().is_ok());
}

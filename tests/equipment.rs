//! Headless regressions: equipment, overflow damage, real PAM slots, Lua commands.
use pvz2_engine::{Game, GameApi, GameTick, WorldPosition, api::ObjectId,
    animation_catalog::AnimationCatalog, equipment::DamageAppearance,
    foundation::GameEvent, scripting::LuaRuntime};
use std::path::Path;

fn setup() -> (Game, ObjectId, ObjectId, DamageAppearance) {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml")).unwrap();
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml")).unwrap();
    let catalog = AnimationCatalog::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")),
        include_str!("../projects/pvz_demo/content/animations/original_combat.toml")).unwrap();
    let plant = catalog.spawn(&mut game, "base:peashooter", WorldPosition { x: 0., y: 0. }).unwrap();
    let zombie = catalog.spawn(&mut game, "base:browncoat", WorldPosition { x: 500., y: 0. }).unwrap();
    let appearance = DamageAppearance::from_toml(include_str!("../projects/pvz_demo/content/cone_damage.toml")).unwrap();
    appearance.sync(&mut game, zombie).unwrap();
    game.drain_events();
    (game, plant, zombie, appearance)
}
fn visible(game: &Game, id: ObjectId, name: &str) -> bool {
    game.draw_sprites(id).unwrap().iter().any(|s| s.sprite_path.iter().any(|n| n == name))
}
#[test]
fn armor_absorbs_and_overflow_reaches_body_once() {
    let (mut g, p, z, _) = setup();
    g.equip_armor(z, "test".into(), 30.).unwrap();
    g.damage_from(p,z,20.,None).unwrap();
    assert_eq!(g.health(z),Some(190.));
    assert_eq!(g.armor(z).unwrap().current,10.);
    g.damage_from(p,z,20.,None).unwrap();
    assert_eq!(g.health(z),Some(180.));
    assert_eq!(g.armor(z).unwrap().current,0.);
    g.damage_from(p,z,20.,None).unwrap();
    assert_eq!(g.health(z),Some(160.));
    let events=g.drain_events();
    assert_eq!(events.iter().filter(|e| matches!(e,GameEvent::ArmorBroken { source:Some(s),target,.. } if *s==p && *target==z)).count(),1);
    assert_eq!(events.iter().filter(|e| matches!(e,GameEvent::ArmorDamaged { source:Some(s),target,.. } if *s==p && *target==z)).count(),2);
}
#[test]
fn cone_stages_and_arm_switch_without_restarting_animation() {
    let (mut g,p,z,a)=setup();
    a.equip(&mut g,z).unwrap();
    g.set_direction(z,-1.,0.).unwrap();
    g.step().unwrap();
    let before=g.animation_state(z);
    a.sync(&mut g,z).unwrap();
    assert_eq!(g.animation_state(z),before);
    assert!(visible(&g,z,&a.armor_layers[0]));
    assert!(!visible(&g,z,&a.armor_layers[1]));
    g.damage_from(p,z,130.,None).unwrap(); a.sync(&mut g,z).unwrap();
    assert!(visible(&g,z,&a.armor_layers[1]));
    g.damage_from(p,z,130.,None).unwrap(); a.sync(&mut g,z).unwrap();
    assert!(visible(&g,z,&a.armor_layers[2]));
    g.damage_from(p,z,110.,None).unwrap(); a.sync(&mut g,z).unwrap();
    assert!(a.armor_layers.iter().all(|s| !visible(&g,z,s)));
    assert_eq!(g.health(z),Some(190.));
    g.damage_from(p,z,100.,None).unwrap(); a.sync(&mut g,z).unwrap();
    assert!(visible(&g,z,"zombie_arm_outer_upper_bone"));
    assert!(!visible(&g,z,"zombie_arm_outer_lower"));
    assert_eq!(g.animation_state(z),before);
}
#[test]
fn armor_does_not_change_browncoat_ten_hit_balance() {
    let (mut g,p,z,_)=setup();
    for _ in 0..9 { g.damage_from(p,z,20.,None).unwrap(); }
    assert_eq!(g.health(z),Some(10.));
    g.damage_from(p,z,20.,None).unwrap();
    assert_eq!(g.health(z),Some(0.));
    assert_eq!(g.drain_events().iter().filter(|e| matches!(e,GameEvent::Died(id) if *id==z)).count(),1);
}
#[test]
fn cone_requires_28_twenty_damage_hits() {
    let (mut g,p,z,a)=setup(); a.equip(&mut g,z).unwrap();
    for _ in 0..27 { g.damage_from(p,z,20.,None).unwrap(); }
    assert_eq!(g.health(z),Some(20.));
    g.damage_from(p,z,20.,None).unwrap();
    assert_eq!(g.health(z),Some(0.));
}
#[test]
fn lua_equipment_uses_command_queue_and_events() {
    let (mut g,p,z,_)=setup(); let lua=LuaRuntime::new().unwrap();
    lua.run(&format!("engine.equip_armor({}, 'test', 15)",z.0)).unwrap();
    assert!(g.armor(z).is_none());
    let mut api=GameApi::default(); for c in lua.take_commands().unwrap() { api.push(c); }
    g.apply(&mut api).unwrap();
    lua.run("engine.on('armor_broken', function(e) engine.set_damage(e.target, 77) end)").unwrap();
    g.damage_from(p,z,20.,None).unwrap();
    lua.dispatch_events(&g.drain_events(),1).unwrap();
    for c in lua.take_commands().unwrap() { api.push(c); }
    g.apply(&mut api).unwrap();
    assert_eq!(g.attack_damage(z),Some(77.));
    lua.run(&format!("engine.remove_armor({})",z.0)).unwrap();
    for c in lua.take_commands().unwrap() { api.push(c); }
    g.apply(&mut api).unwrap(); assert!(g.armor(z).is_none());
}
#[test]
fn invalid_armor_leaves_existing_item_untouched() {
    let (mut g,_,z,_)=setup(); g.equip_armor(z,"test".into(),30.).unwrap();
    assert!(g.equip_armor(z,"".into(),f32::NAN).is_err());
    assert_eq!(g.armor(z).unwrap().current,30.);
}

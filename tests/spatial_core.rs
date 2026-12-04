//! Integration coverage for the indexed fixed-tick runtime and neutral constructor.
use pvz2_engine::{Game, GameTick, WorldPosition, api::ObjectId,
    combat::WeaponSpec, foundation::{GameEvent, LocalTransform, FactionRelations},
    targeting::{Detection, TargetingProfile}, scripting::LuaRuntime};

fn world() -> Game {
    let mut g = Game::new_neutral(GameTick::Hz30);
    for (id, faction) in [("test:source", "a"), ("test:target", "b")] {
        g.definitions.add_toml(&format!("id = '{id}'\nfaction = '{faction}'\n[stats]\nhp = 100.0\ndamage = 10.0\nspeed = 0.0\n")).unwrap();
    }
    g.set_faction_relation("a", "b", true);
    g
}
fn spawn(g: &mut Game, source: bool, x: f32, y: f32) -> ObjectId {
    g.spawn(if source { "test:source" } else { "test:target" }, WorldPosition { x, y }).unwrap()
}
fn weapon() -> WeaponSpec {
    WeaponSpec { range: 30., interval_seconds: 1., projectile_speed: 0., projectile_radius: 0., projectile_lifetime: 0., damage_kind: None }
}

#[test]
fn indexed_weapon_matches_public_query_for_each_shape() {
    let shapes = [Detection::Circle { radius: 30. }, Detection::Rectangle { half_width: 35., half_height: 4. },
        Detection::Sector { dx: 1., dy: 0., radius: 50., half_angle: 0.4 },
        Detection::Line { dx: 1., dy: 0., length: 50., half_width: 4. }, Detection::All];
    for detection in shapes {
        let mut g = world();
        let source = spawn(&mut g, true, 0., 0.);
        for i in 0..150 { spawn(&mut g, false, i as f32 * 50. + 100., 0.); }
        for (x,y) in [(30.,0.), (20.,5.), (-20.,0.), (15.,0.), (15.,0.)] { spawn(&mut g,false,x,y); }
        let profile = TargetingProfile { detection, ..TargetingProfile::circle(30.) };
        let expected = g.query_targets(source, &profile).unwrap()[0];
        g.configure_weapon(source, weapon()).unwrap();
        g.configure_targeting(source, profile).unwrap();
        g.drain_events();
        g.step().unwrap();
        assert!(g.drain_events().contains(&GameEvent::AttackFired { source, target: expected }));
        assert_eq!(g.health(expected), Some(90.));
    }
}

#[test]
fn contacts_keep_id_order_and_survive_checkpoint() {
    let mut g = world();
    let a = spawn(&mut g,true,-5.,0.);
    let b = spawn(&mut g,false,5.,0.);
    let c = spawn(&mut g,false,0.,0.);
    for id in [a,b,c] { g.set_collider(id,5.,5.,id==a).unwrap(); }
    g.drain_events(); g.step().unwrap();
    let enter: Vec<_> = g.drain_events().into_iter().filter(|e| matches!(e,GameEvent::CollisionEnter {..})).collect();
    assert_eq!(enter, vec![GameEvent::CollisionEnter {first:a,second:b}, GameEvent::CollisionEnter {first:a,second:c}, GameEvent::CollisionEnter {first:b,second:c}]);
    let mut restored = Game::from_checkpoint(&g.save_checkpoint().unwrap()).unwrap();
    g.step().unwrap(); restored.step().unwrap();
    assert_eq!(g.drain_events(),restored.drain_events());
    assert_eq!(restored.trigger_occupants(a),vec![b,c]);
}

#[test]
fn swept_projectile_prefers_first_hit_and_id_tie() {
    let mut g = world();
    let source = spawn(&mut g,true,-100.,0.);
    let far = spawn(&mut g,false,80.,0.);
    let first = spawn(&mut g,false,20.,3.);
    let tie = spawn(&mut g,false,20.,-3.);
    for id in [far,first,tie] { g.set_collider(id,3.,3.,false).unwrap(); }
    let p = g.fire_projectile(source,(1.,0.),10.,9000.,0.,1.,None).unwrap();
    g.step().unwrap();
    assert!(!g.contains(p));
    assert_eq!(g.health(first),Some(90.));
    assert_eq!(g.health(tie),Some(100.));
    assert_eq!(g.health(far),Some(100.));
}

#[test]
fn lua_still_sees_candidates_rejected_by_rust() {
    let mut g = world();
    let source = spawn(&mut g,true,0.,0.);
    let near = spawn(&mut g,false,10.,0.);
    let far = spawn(&mut g,false,20.,0.);
    g.configure_weapon(source,weapon()).unwrap();
    g.set_target_predicate(source,move |c| c.id != near).unwrap();
    let lua = LuaRuntime::new().unwrap();
    lua.run("seen = 0; function check(t) seen = seen + 1; return true end").unwrap();
    g.set_lua_target_predicate(source,"check").unwrap();
    g.step_with_lua(&lua).unwrap();
    lua.run("assert(seen == 2)").unwrap();
    assert_eq!(g.health(near),Some(100.));
    assert_eq!(g.health(far),Some(90.));
}

#[test]
fn hierarchy_reparent_and_restore_preserve_world_coordinates() {
    let mut g = world();
    let root = spawn(&mut g,true,100.,10.);
    let child = spawn(&mut g,false,20.,5.);
    let grandchild = spawn(&mut g,false,5.,-5.);
    g.set_parent(child,Some(root)).unwrap();
    g.set_parent(grandchild,Some(child)).unwrap();
    g.set_transform(root,LocalTransform::translation(-100.,30.)).unwrap();
    let p = g.position(grandchild).unwrap();
    assert_eq!((p.x,p.y),(-75.,30.));
    let restored = Game::from_checkpoint(&g.save_checkpoint().unwrap()).unwrap();
    let p = restored.position(grandchild).unwrap();
    assert_eq!((p.x,p.y),(-75.,30.));
}

#[test]
fn neutral_world_has_no_implicit_pvz_relations() {
    let mut g = Game::new_neutral(GameTick::Hz60);
    for (id,faction) in [("test:a","plants"),("test:b","zombies")] {
        g.definitions.add_toml(&format!("id='{id}'\nfaction='{faction}'\n[stats]\nhp=10.0\n")).unwrap();
    }
    let a = g.spawn("test:a",WorldPosition{x:0.,y:0.}).unwrap();
    let b = g.spawn("test:b",WorldPosition{x:1.,y:0.}).unwrap();
    assert!(!g.can_damage(a,b).unwrap());
    g.set_faction_relation("plants","zombies",true);
    assert!(g.can_damage(a,b).unwrap());
    assert!(!g.can_damage(b,a).unwrap());
    let restored = Game::from_checkpoint(&g.save_checkpoint().unwrap()).unwrap();
    assert!(restored.can_damage(a,b).unwrap());
    assert!(!restored.can_damage(b,a).unwrap());
    let _ = Game::with_faction_relations(GameTick::Hz30,FactionRelations::default());
}

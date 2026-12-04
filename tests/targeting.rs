//! pre14: targeting is independent of any named game-object class.
use pvz2_engine::{
    Game, GameApi, GameTick, WorldPosition,
    api::ObjectId,
    combat::WeaponSpec,
    scripting::LuaRuntime,
    targeting::{Detection, TargetSelection, TargetingProfile},
};

fn world() -> (Game, ObjectId, ObjectId, ObjectId, ObjectId) {
    let mut g = Game::new(GameTick::Hz30);
    g.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))
        .unwrap();
    g.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))
        .unwrap();
    let s = g
        .spawn("base:peashooter", WorldPosition { x: 0., y: 0. })
        .unwrap();
    let a = g
        .spawn("base:browncoat", WorldPosition { x: 60., y: 0. })
        .unwrap();
    let b = g
        .spawn("base:browncoat", WorldPosition { x: 95., y: 3. })
        .unwrap();
    let c = g
        .spawn("base:browncoat", WorldPosition { x: 80., y: 30. })
        .unwrap();
    for id in [s, a, b, c] {
        g.set_direction(id, 0., 0.).unwrap();
    }
    (g, s, a, b, c)
}

fn line() -> TargetingProfile {
    TargetingProfile {
        detection: Detection::Line {
            dx: 1.,
            dy: 0.,
            length: 150.,
            half_width: 5.,
        },
        selection: TargetSelection::FarthestForward,
        require_hostile: true,
        faction: None,
        min_health: None,
        max_health: None,
    }
}

#[test]
fn line_and_custom_filters_are_composable() {
    let (g, s, a, b, c) = world();
    assert_eq!(g.query_targets(s, &line()).unwrap(), vec![b, a]);
    assert!(!g.query_targets(s, &line()).unwrap().contains(&c));
    assert_eq!(
        g.query_targets_with(s, &line(), |candidate| candidate.position.0 < 80.)
            .unwrap(),
        vec![a]
    );
}

#[test]
fn automatic_weapon_respects_configured_line() {
    let (mut g, s, a, b, c) = world();
    g.configure_targeting(s, line()).unwrap();
    g.configure_weapon(
        s,
        WeaponSpec {
            range: 2.,
            interval_seconds: 1.,
            projectile_speed: 0.,
            projectile_radius: 0.,
            projectile_lifetime: 0.,
            damage_kind: None,
        },
    )
    .unwrap();
    let (hp_a, hp_b, hp_c) = (g.health(a), g.health(b), g.health(c));
    g.step().unwrap();
    assert_eq!(g.health(a), hp_a);
    assert!(g.health(b).unwrap() < hp_b.unwrap());
    assert_eq!(g.health(c), hp_c);
}

#[test]
fn queued_targeting_and_lua_predicate() {
    let (mut g, s, a, b, _) = world();
    let mut api = GameApi::default();
    api.configure_targeting(s, line()).unwrap();
    g.apply(&mut api).unwrap();
    assert_eq!(g.targeting_profile(s), Some(&line()));
    let lua = LuaRuntime::new().unwrap();
    lua.run("function only_close(t) return t.x < 80 end")
        .unwrap();
    assert_eq!(
        lua.query_targets_with_lua(&g, s, &line(), "only_close")
            .unwrap(),
        vec![a]
    );
    lua.run("engine.configure_targeting(1, '{\"detection\":{\"kind\":\"circle\",\"radius\":70}}')")
        .unwrap();
    let mut api2 = GameApi::default();
    for command in lua.take_commands().unwrap() {
        api2.push(command);
    }
    g.apply(&mut api2).unwrap();
    assert_eq!(
        g.query_targets(s, g.targeting_profile(s).unwrap()).unwrap(),
        vec![a]
    );
    assert!(g.contains(b));
}

#[test]
fn ranking_is_stable_and_custom_sort_works() {
    let (g, s, a, b, _) = world();
    let mut profile = line();
    profile.selection = TargetSelection::Nearest;
    assert_eq!(g.query_targets(s, &profile).unwrap(), vec![a, b]);
    let reversed = g
        .query_targets_sorted_by(s, &profile, |x, y| y.position.0.total_cmp(&x.position.0))
        .unwrap();
    assert_eq!(reversed, vec![b, a]);
}

#[test]
fn toml_targeting_can_compile_without_weapon() {
    let mut g = Game::new(GameTick::Hz30);
    g.definitions
        .add_toml(
            r#"
        id="test:generic"
        faction="any"
        [stats]
        hp=100
        [targeting]
        selection="farthest_forward"
        require_hostile=false
        [targeting.detection]
        kind="line"
        dx=1
        dy=0
        length=300
        half_width=10
    "#,
        )
        .unwrap();
    let id = g
        .spawn("test:generic", WorldPosition { x: 0., y: 0. })
        .unwrap();
    assert_eq!(
        g.targeting_profile(id).unwrap().selection,
        TargetSelection::FarthestForward
    );
}

#[test]
fn arbitrary_sine_cosine_intersection_filter_is_supported() {
    // One possible user rule: targets must lie near a point where sin(x)=cos(x)
    // and their y coordinate must match the curve. All coordinates are in
    // user-defined world units; no trigonometric rule is hard-coded into ECS.
    let (mut g, s, a, b, _) = world();
    let intersection_x = std::f32::consts::FRAC_PI_4;
    g.set_transform(
        a,
        pvz2_engine::foundation::LocalTransform::translation(intersection_x, intersection_x.sin()),
    )
    .unwrap();
    g.set_transform(
        b,
        pvz2_engine::foundation::LocalTransform::translation(1.0, 1.0),
    )
    .unwrap();
    let profile = TargetingProfile {
        detection: Detection::All,
        selection: TargetSelection::Nearest,
        require_hostile: true,
        faction: None,
        min_health: None,
        max_health: None,
    };
    let results = g
        .query_targets_with(s, &profile, |candidate| {
            let (x, y) = candidate.position;
            (x.sin() - x.cos()).abs() < 0.001 && (y - x.sin()).abs() < 0.001
        })
        .unwrap();
    assert_eq!(results, vec![a]);
}

#[test]
fn automatic_weapon_uses_custom_registered_predicate() {
    let (mut g, s, a, b, c) = world();
    // Built-in line geometry includes A and B. An author predicate restricts
    // it further, so only A may be attacked despite B being further forward.
    g.configure_targeting(s, line()).unwrap();
    g.set_target_predicate(s, |candidate| candidate.position.0 < 80.0)
        .unwrap();
    g.configure_weapon(
        s,
        WeaponSpec {
            range: 1.0,
            interval_seconds: 1.0,
            projectile_speed: 0.0,
            projectile_radius: 0.0,
            projectile_lifetime: 0.0,
            damage_kind: None,
        },
    )
    .unwrap();
    let b_before = g.health(b);
    g.step().unwrap();
    assert!(g.health(a).unwrap() < 100.0);
    assert_eq!(g.health(b), b_before);
    assert_eq!(g.health(c), Some(100.0));
    g.clear_target_predicate(s).unwrap();
    assert!(g.targeting_profile(s).is_some());
}

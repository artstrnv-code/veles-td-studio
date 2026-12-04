//! pre7: game-domain integration tests. `cargo test --test combat`.
use pvz2_engine::{
    Game, GameApi, GameTick, WorldPosition, combat::WeaponSpec, foundation::GameEvent,
    scripting::LuaRuntime,
};

fn setup() -> Game {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))
        .unwrap();
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))
        .unwrap();
    game
}

fn stationary_pair() -> (Game, pvz2_engine::api::ObjectId, pvz2_engine::api::ObjectId) {
    let mut game = setup();
    let plant = game
        .spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 })
        .unwrap();
    let zombie = game
        .spawn("base:browncoat", WorldPosition { x: 100.0, y: 0.0 })
        .unwrap();
    game.set_direction(plant, 0.0, 0.0).unwrap();
    game.set_direction(zombie, 0.0, 0.0).unwrap();
    game.set_collider(zombie, 5.0, 5.0, false).unwrap();
    (game, plant, zombie)
}

fn weapon(speed: f32) -> WeaponSpec {
    WeaponSpec {
        range: 150.0,
        interval_seconds: 0.4,
        projectile_speed: speed,
        projectile_radius: 2.0,
        projectile_lifetime: 2.0,
        damage_kind: Some("physical".into()),
    }
}

#[test]
fn projectile_hit_through_large_tick_distance() {
    let (mut game, plant, zombie) = stationary_pair();
    let before = game.health(zombie).unwrap();
    game.configure_weapon(plant, weapon(6000.0)).unwrap();
    game.drain_events();
    game.step().unwrap();
    assert_eq!(game.health(zombie), Some(before - 20.0));
    let events = game.drain_events();
    assert!(events.iter().any(|e| matches!(e, GameEvent::AttackFired{source, target} if *source == plant && *target == zombie)));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, GameEvent::ProjectileHit{target, ..} if *target == zombie))
    );
    assert!(events.iter().any(|e| matches!(e, GameEvent::Damage{source: Some(s), target, ..} if *s == plant && *target == zombie)));
    assert_eq!(game.entity_count(), 2); // projectile consumed
}

#[test]
fn direct_attacks_use_factions_and_cooldown() {
    let (mut game, plant, zombie) = stationary_pair();
    let start = game.health(zombie).unwrap();
    game.configure_weapon(plant, weapon(0.0)).unwrap();
    game.step().unwrap();
    assert_eq!(game.health(zombie), Some(start - 20.0));
    for _ in 0..5 {
        game.step().unwrap();
    }
    assert_eq!(game.health(zombie), Some(start - 20.0));
    game.set_faction_relation("plants", "zombies", false);
    for _ in 0..30 {
        game.step().unwrap();
    }
    assert_eq!(game.health(zombie), Some(start - 20.0));
}

#[test]
fn projectile_misses_other_lane_and_expires() {
    let (mut game, plant, zombie) = stationary_pair();
    game.set_transform(
        zombie,
        pvz2_engine::foundation::LocalTransform::translation(100.0, 80.0),
    )
    .unwrap();
    let projectile = game
        .fire_projectile(plant, (1.0, 0.0), 20.0, 100.0, 2.0, 0.1, None)
        .unwrap();
    let hp = game.health(zombie);
    for _ in 0..5 {
        game.step().unwrap();
    }
    assert!(!game.contains(projectile));
    assert_eq!(game.health(zombie), hp);
    assert!(
        game.drain_events()
            .iter()
            .any(|e| matches!(e, GameEvent::ProjectileExpired(id) if *id == projectile))
    );
}

#[test]
fn owner_can_despawn_while_projectile_retains_faction() {
    let (mut game, plant, zombie) = stationary_pair();
    let projectile = game
        .fire_projectile(plant, (1.0, 0.0), 25.0, 300.0, 3.0, 2.0, None)
        .unwrap();
    game.despawn(plant).unwrap();
    let hp = game.health(zombie).unwrap();
    for _ in 0..12 {
        game.step().unwrap();
    }
    assert!(!game.contains(projectile));
    assert_eq!(game.health(zombie), Some(hp - 25.0));
}

#[test]
fn lua_weapon_commands_use_shared_queue() {
    let (mut game, plant, zombie) = stationary_pair();
    let lua = LuaRuntime::new().unwrap();
    lua.run(&format!(
        "engine.configure_weapon({}, 150, 0.4, 0, 2, 1, 'physical')",
        plant.0
    ))
    .unwrap();
    let mut api = GameApi::default();
    for cmd in lua.take_commands().unwrap() {
        api.push(cmd);
    }
    game.apply(&mut api).unwrap();
    let hp = game.health(zombie).unwrap();
    game.step().unwrap();
    assert!(game.health(zombie).unwrap() < hp);
}

#[test]
fn toml_compiles_equipped_weapon() {
    let mut game = setup();
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter_combat.toml"))
        .unwrap();
    let plant = game
        .spawn(
            "example:peashooter_combat",
            WorldPosition { x: 0.0, y: 0.0 },
        )
        .unwrap();
    let zombie = game
        .spawn("base:browncoat", WorldPosition { x: 100.0, y: 0.0 })
        .unwrap();
    game.set_direction(zombie, 0.0, 0.0).unwrap();
    game.set_collider(zombie, 5.0, 5.0, false).unwrap();
    let hp = game.health(zombie).unwrap();
    for _ in 0..12 {
        game.step().unwrap();
    }
    assert!(game.health(zombie).unwrap() < hp);
    assert!(game.contains(plant));
}

#[test]
fn projectile_hits_first_enemy_not_friendly_unit() {
    let (mut game, plant, zombie) = stationary_pair();
    let friendly = game
        .spawn("base:peashooter", WorldPosition { x: 30.0, y: 0.0 })
        .unwrap();
    let nearer_enemy = game
        .spawn("base:browncoat", WorldPosition { x: 60.0, y: 0.0 })
        .unwrap();
    game.set_direction(friendly, 0.0, 0.0).unwrap();
    game.set_direction(nearer_enemy, 0.0, 0.0).unwrap();
    game.set_collider(friendly, 5.0, 5.0, false).unwrap();
    game.set_collider(nearer_enemy, 5.0, 5.0, false).unwrap();
    let friendly_hp = game.health(friendly);
    let far_hp = game.health(zombie);
    let near_hp = game.health(nearer_enemy).unwrap();
    game.fire_projectile(plant, (1.0, 0.0), 30.0, 6000.0, 1.0, 1.0, None)
        .unwrap();
    game.step().unwrap();
    assert_eq!(game.health(friendly), friendly_hp);
    assert_eq!(game.health(zombie), far_hp);
    assert_eq!(game.health(nearer_enemy), Some(near_hp - 30.0));
}

#[test]
fn damage_resistance_applies_to_projectile_hit() {
    let (mut game, plant, zombie) = stationary_pair();
    let mut api = GameApi::default();
    api.set_resistance(zombie, "physical", 50.0).unwrap();
    api.fire_projectile(
        plant,
        1.0,
        0.0,
        40.0,
        6000.0,
        1.0,
        1.0,
        Some("physical".into()),
    )
    .unwrap();
    game.apply(&mut api).unwrap();
    let hp = game.health(zombie).unwrap();
    game.step().unwrap();
    assert_eq!(game.health(zombie), Some(hp - 20.0));
}

#[test]
fn invalid_weapon_toml_is_rejected_on_compile() {
    let mut game = setup();
    let invalid = include_str!("../projects/pvz_demo/content/peashooter_combat.toml")
        .replace("interval_seconds = 1.5", "interval_seconds = 0");
    assert!(game.definitions.add_toml(&invalid).is_err());
}

#[test]
fn projectile_can_hit_colocated_enemy() {
    let (mut game, plant, zombie) = stationary_pair();
    game.set_transform(
        zombie,
        pvz2_engine::foundation::LocalTransform::translation(0.0, 0.0),
    )
    .unwrap();
    game.configure_weapon(plant, weapon(100.0)).unwrap();
    let hp = game.health(zombie).unwrap();
    game.step().unwrap();
    assert_eq!(game.health(zombie), Some(hp - 20.0));
}

#[test]
fn projectile_preserves_original_faction_when_owner_changes() {
    let (mut game, plant, zombie) = stationary_pair();
    let shot = game
        .fire_projectile(plant, (1.0, 0.0), 25.0, 6000.0, 2.0, 1.0, None)
        .unwrap();
    game.set_faction(plant, "zombies").unwrap();
    let hp = game.health(zombie).unwrap();
    game.step().unwrap();
    assert!(!game.contains(shot));
    assert_eq!(game.health(zombie), Some(hp - 25.0));
    assert!(game.drain_events().iter().any(|e| matches!(e,
        GameEvent::Damage { source: Some(s), target, .. }
        if *s == shot && *target == zombie)));
}

#[test]
fn projectiles_without_health_cannot_receive_damage() {
    let (mut game, plant, zombie) = stationary_pair();
    let shot = game
        .fire_projectile(plant, (1.0, 0.0), 20.0, 100.0, 2.0, 1.0, None)
        .unwrap();
    assert!(game.damage_from(zombie, shot, 5.0, None).is_err());
    assert!(game.contains(shot));
}

#[test]
fn offset_hitbox_matches_pam_body_instead_of_entity_origin() {
    let (mut game, plant, zombie) = stationary_pair();
    game.set_collider(zombie, 10., 10., false).unwrap();
    game.set_collider_offset(zombie, 25., 100.).unwrap();
    let initial = game.health(zombie).unwrap();
    game.fire_projectile_from(plant, WorldPosition { x: 0., y: 100. },
        (1., 0.), 20., 6000., 2., 2., Some("physical".into())).unwrap();
    game.step().unwrap();
    assert_eq!(game.health(zombie), Some(initial - 20.));
}

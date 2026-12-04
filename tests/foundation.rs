//! Integration tests for the pre5 foundation. Run using `cargo test`.
use pvz2_engine::{
    api::GameApi,
    core::{Game, GameTick, WorldPosition},
    foundation::{GameEvent, LocalTransform, OnParentRemoved},
};

fn game() -> Game {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))
        .unwrap();
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))
        .unwrap();
    game
}

#[test]
fn hierarchy_and_cycle_guards() {
    let mut g = game();
    let parent = g
        .spawn("base:peashooter", WorldPosition { x: 100.0, y: 200.0 })
        .unwrap();
    let child = g
        .spawn_child(
            "base:browncoat",
            parent,
            LocalTransform::translation(10.0, 5.0),
        )
        .unwrap();
    assert_eq!(g.parent(child), Some(parent));
    assert_eq!(g.position(child).unwrap().x, 110.0);
    assert_eq!(g.position(child).unwrap().y, 205.0);
    assert!(g.set_parent(parent, Some(child)).is_err());
    g.set_child_policy(parent, OnParentRemoved::Detach).unwrap();
    g.despawn(parent).unwrap();
    assert!(g.contains(child));
    assert_eq!(g.parent(child), None);
    assert_eq!(g.position(child).unwrap().x, 110.0);
}

#[test]
fn hierarchy_default_deletes_children() {
    let mut g = game();
    let p = g
        .spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 })
        .unwrap();
    let c = g
        .spawn_child("base:browncoat", p, LocalTransform::translation(0.0, 0.0))
        .unwrap();
    g.despawn(p).unwrap();
    assert!(!g.contains(p));
    assert!(!g.contains(c));
}

#[test]
fn faction_rules_are_directed() {
    let mut g = game();
    let plant = g
        .spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 })
        .unwrap();
    let zombie = g
        .spawn("base:browncoat", WorldPosition { x: 10.0, y: 0.0 })
        .unwrap();
    assert!(g.can_damage(plant, zombie).unwrap()); // faction comes from TOML, not tags
    g.set_faction(plant, "plants").unwrap();
    g.set_faction(zombie, "zombies").unwrap();
    assert!(g.can_damage(plant, zombie).unwrap());
    g.set_faction_relation("zombies", "plants", false);
    assert!(!g.can_damage(zombie, plant).unwrap());
    assert!(!g.damage_from(zombie, plant, 10.0, None).unwrap());
    assert!(g.damage_from(plant, zombie, 10.0, None).unwrap());
    assert_eq!(g.targets_in_range(plant, 11.0).unwrap(), vec![zombie]);
}

#[test]
fn movement_collisions_and_fixed_ticks() {
    let mut g = game();
    let a = g
        .spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 })
        .unwrap();
    let b = g
        .spawn("base:browncoat", WorldPosition { x: 12.0, y: 0.0 })
        .unwrap();
    // Stop the plant, allow the zombie to move left into the plant's hitbox.
    g.set_direction(a, 0.0, 0.0).unwrap();
    g.set_collider(a, 5.0, 5.0, false).unwrap();
    g.set_collider(b, 5.0, 5.0, false).unwrap();
    let mut enter = false;
    for _ in 0..40 {
        g.step().unwrap();
        enter |= g
            .drain_events()
            .into_iter()
            .any(|e| matches!(e, GameEvent::CollisionEnter { .. }));
    }
    // Browncoat default speed is defined in the content file; assert that this loop advances.
    assert_eq!(g.tick_index(), 40);
    assert!(g.position(b).unwrap().x < 12.0);
    assert!(enter);
}

#[test]
fn queued_api_matches_direct_calls() {
    let mut g = game();
    let id = g
        .spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 })
        .unwrap();
    let mut api = GameApi::default();
    api.set_direction(id, 0.0, 1.0).unwrap();
    api.set_faction(id, "custom:test").unwrap();
    api.set_collider(id, 2.0, 4.0, true).unwrap();
    g.apply(&mut api).unwrap();
    assert_eq!(g.faction(id), Some("custom:test"));
    assert_eq!(api.take_commands().len(), 0);
}

#[test]
fn clock_accumulates_without_render_frame_dependence() {
    let mut game = game();
    assert_eq!(game.advance_seconds(0.5, 100).unwrap(), 15);
    assert_eq!(game.advance_seconds(0.5, 100).unwrap(), 15);
    assert_eq!(game.tick_index(), 30);
    assert!(game.interpolation_alpha() < 0.00001);
}

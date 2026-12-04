//! Integration tests use the actual 30-fps gameplay PAM resources, without graphics.
use pvz2_engine::{Game, GameTick, WorldPosition, animation_catalog::AnimationCatalog,
    animated_combat::{AnimatedDuel, DuelConfig}, foundation::GameEvent,
    visual::{AtlasResolver, AttachmentRegistry}};
use std::path::Path;

const CATALOG: &str = include_str!("../projects/pvz_demo/content/animations/original_combat.toml");
const CONFIG: &str = include_str!("../projects/pvz_demo/content/animated_duel.toml");

fn setup(gap: f32) -> (Game, AnimatedDuel, AtlasResolver, AttachmentRegistry) {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml")).unwrap();
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml")).unwrap();
    let catalog = AnimationCatalog::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")), CATALOG).unwrap();
    let plant = catalog.spawn(&mut game, "base:peashooter", WorldPosition { x: 320., y: 340. }).unwrap();
    let zombie = catalog.spawn(&mut game, "base:browncoat", WorldPosition { x: 320. + gap, y: 340. }).unwrap();
    let duel = AnimatedDuel::new(&mut game, plant, zombie, DuelConfig::from_toml(CONFIG).unwrap()).unwrap();
    let atlas = AtlasResolver::from_toml(include_str!("../projects/pvz_demo/content/atlas_manifest_exact.toml")).unwrap();
    let sockets = AttachmentRegistry::from_toml(include_str!("../projects/pvz_demo/content/animations/original_attachments.toml")).unwrap();
    (game, duel, atlas, sockets)
}

#[test]
fn one_manual_shot_is_created_at_pam_event_and_hits_body() {
    let (mut game, mut duel, atlas, sockets) = setup(505.);
    duel.auto_shoot = false;
    duel.walking = false;
    duel.request_shot();
    let initial = game.health(duel.melee).unwrap();
    let mut shots = 0;
    for tick in 1..=75 {
        let report = duel.step(&mut game, &atlas, &sockets).unwrap();
        assert_eq!(report.missing_sockets, 0);
        if tick < 16 { assert!(report.projectiles.is_empty()); }
        if tick == 16 { assert_eq!(report.projectiles.len(), 1); }
        shots += report.projectiles.len();
    }
    assert_eq!(shots, 1);
    assert_eq!(game.health(duel.melee), Some(initial - 20.));
    let events = game.drain_events();
    assert_eq!(events.iter().filter(|e| matches!(e, GameEvent::ProjectileHit { target, .. }
        if *target == duel.melee)).count(), 1);
    assert!(events.iter().any(|e| matches!(e, GameEvent::Damage { source: Some(s), target, .. }
        if *s == duel.ranged && *target == duel.melee)));
}

#[test]
fn zombie_stops_at_contact_and_bites_only_on_marked_frames() {
    let (mut game, mut duel, atlas, sockets) = setup(122.);
    duel.auto_shoot = false;
    let start_hp = game.health(duel.ranged).unwrap();
    for _ in 0..10 {
        assert_eq!(duel.step(&mut game, &atlas, &sockets).unwrap().bites, 0);
    }
    assert!(duel.eating());
    assert_eq!(game.logical_animation_state(duel.melee), Some("attack"));
    let stopped = game.position(duel.melee).unwrap().x;
    assert!((stopped - 438.).abs() < 0.01);
    let mut bites = 0;
    for _ in 0..80 {
        let report = duel.step(&mut game, &atlas, &sockets).unwrap();
        bites += report.bites;
        assert_eq!(game.position(duel.melee).unwrap().x, stopped);
    }
    assert!(bites >= 2);
    assert_eq!(game.health(duel.ranged), Some(start_hp - bites as f32 * 10.));
}

#[test]
fn looping_eat_does_not_reset_and_emits_each_marker_once() {
    let (mut game, mut duel, atlas, sockets) = setup(118.);
    duel.auto_shoot = false;
    let mut bites = 0;
    for _ in 0..518 { // two complete 259-frame eat loops
        bites += duel.step(&mut game, &atlas, &sockets).unwrap().bites;
        assert_eq!(game.logical_animation_state(duel.melee), Some("attack"));
    }
    assert_eq!(bites, 16);
    assert_eq!(game.health(duel.ranged), Some(140.));
}

#[test]
fn plant_is_removed_at_zero_health_and_zombie_resumes_walking() {
    let (mut game, mut duel, atlas, sockets) = setup(118.);
    duel.auto_shoot = false;
    for _ in 0..1500 {
        duel.step(&mut game, &atlas, &sockets).unwrap();
        if !game.contains(duel.ranged) { break; }
    }
    assert!(!game.contains(duel.ranged));
    let x = game.position(duel.melee).unwrap().x;
    for _ in 0..10 { duel.step(&mut game, &atlas, &sockets).unwrap(); }
    assert!(game.position(duel.melee).unwrap().x < x);
    assert_eq!(game.logical_animation_state(duel.melee), Some("walk"));
    let events = game.drain_events();
    assert_eq!(events.iter().filter(|e| matches!(e, GameEvent::Died(id) if *id == duel.ranged)).count(), 1);
}

#[test]
fn ranged_actor_kills_zombie_and_death_clip_finishes_before_removal() {
    let (mut game, mut duel, atlas, sockets) = setup(505.);
    duel.walking = false;
    let mut death_frames = 0;
    for _ in 0..750 {
        duel.step(&mut game, &atlas, &sockets).unwrap();
        if !game.contains(duel.melee) { break; }
        if game.health(duel.melee) == Some(0.) {
            death_frames += 1;
            assert_eq!(game.logical_animation_state(duel.melee), Some("death"));
        }
    }
    assert!(death_frames >= 50, "death must remain visible until clip ends");
    assert!(!game.contains(duel.melee));
    assert_eq!(game.health(duel.ranged), Some(300.));
    let events = game.drain_events();
    assert_eq!(events.iter().filter(|e| matches!(e, GameEvent::Died(id) if *id == duel.melee)).count(), 1);
    assert_eq!(events.iter().filter(|e| matches!(e, GameEvent::Despawned(id) if *id == duel.melee)).count(), 1);
}

#[test]
fn faction_filter_prevents_friendly_bites_and_shots() {
    let (mut game, mut duel, atlas, sockets) = setup(118.);
    game.set_faction_relation("zombies", "plants", false);
    game.set_faction_relation("plants", "zombies", false);
    duel.walking = false;
    for _ in 0..100 {
        let r = duel.step(&mut game, &atlas, &sockets).unwrap();
        assert!(r.projectiles.is_empty());
        assert_eq!(r.bites, 0);
    }
    assert_eq!(game.health(duel.ranged), Some(300.));
    assert_eq!(game.health(duel.melee), Some(190.));
}

#[test]
fn batching_render_frames_keeps_fixed_tick_combat_identical() {
    let (mut a, mut da, atlas, sockets) = setup(118.);
    let (mut b, mut db, _, _) = setup(118.);
    da.auto_shoot = false;
    db.auto_shoot = false;
    let mut direct = 0;
    let mut batched = 0;
    for _ in 0..120 { direct += da.step(&mut a, &atlas, &sockets).unwrap().bites; }
    for _ in 0..30 {
        batched += db.advance(&mut b, 4. / 30., 8, &atlas, &sockets).unwrap().bites;
    }
    assert_eq!(a.tick_index(), b.tick_index());
    assert_eq!(direct, batched);
    assert_eq!(a.health(da.ranged), b.health(db.ranged));
}

#[test]
fn invalid_combat_profiles_and_frame_markers_fail_at_load() {
    assert!(DuelConfig::from_toml(&CONFIG.replace("reach = 118.0", "reach = -1.0")).is_err());
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo"));
    assert!(AnimationCatalog::load(root, &CATALOG.replace("frame = 189", "frame = 9999")).is_err());
    assert!(AnimationCatalog::load(root, &CATALOG.replace("frame = 216", "frame = 189")).is_err());
}

#[test]
fn debug_death_cancels_eating_without_postmortem_damage() {
    let (mut game, mut duel, atlas, sockets) = setup(118.);
    duel.auto_shoot = false;
    for _ in 0..20 { duel.step(&mut game, &atlas, &sockets).unwrap(); }
    duel.defeat_melee(&mut game).unwrap();
    for _ in 0..80 {
        assert_eq!(duel.step(&mut game, &atlas, &sockets).unwrap().bites, 0);
    }
    assert_eq!(game.health(duel.ranged), Some(300.));
    assert!(!game.contains(duel.melee));
}

#[test]
fn other_lane_does_not_trigger_attacks() {
    let (mut game, mut duel, atlas, sockets) = setup(118.);
    game.set_transform(duel.melee, pvz2_engine::foundation::LocalTransform::translation(438., 452.)).unwrap();
    duel.walking = false;
    for _ in 0..120 {
        let r = duel.step(&mut game, &atlas, &sockets).unwrap();
        assert!(r.projectiles.is_empty());
        assert_eq!(r.bites, 0);
    }
    assert_eq!(game.health(duel.ranged), Some(300.));
    assert_eq!(game.health(duel.melee), Some(190.));
}

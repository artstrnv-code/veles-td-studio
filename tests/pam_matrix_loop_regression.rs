//! pre24.4: exercise original stop markers, matrix orientation and repeated walk.
use pvz2_engine::{
    Game, GameTick, WorldPosition,
    animation::{AnimationAsset, AnimationPlayer, FrameSnapshot, SpriteTimeline},
    animation_catalog::AnimationCatalog,
    pam_import::import_pam_json,
};
use std::{path::Path, sync::Arc};

const ZOMBIE: &str = include_str!("../projects/pvz_demo/content/animations/zombie_tutorial.pam.json");
const PLANT: &str = include_str!("../projects/pvz_demo/content/animations/peashooter_original.pam.json");

#[test]
fn named_loop_respects_stop_as_segment_boundary() {
    let frames = (0..6).map(|n| FrameSnapshot {
        label: if n == 0 { Some("walk".into()) } else { None },
        stop: n == 2,
        ..Default::default()
    }).collect();
    let asset = Arc::new(AnimationAsset {
        images: vec![], sprites: vec![],
        main: SpriteTimeline::new("main", 30., frames).unwrap(),
    });
    let mut p = AnimationPlayer::new(asset);
    p.play("walk", true).unwrap();
    assert_eq!(p.end_frame, 2);
    p.advance(2.0 / 30.0).unwrap();
    assert_eq!(p.frame, 2);
    assert!(p.playing);
    p.advance(1.0 / 30.0).unwrap();
    assert_eq!(p.frame, 0);
    p.play("walk", false).unwrap();
    p.advance(1.0).unwrap();
    assert_eq!(p.frame, 2);
    assert!(!p.playing);
}

#[test]
fn original_zombie_walk_loops_three_times() {
    let mut p = AnimationPlayer::new(Arc::new(import_pam_json(ZOMBIE).unwrap()));
    p.play("walk", true).unwrap();
    assert_eq!((p.start_frame, p.end_frame), (63, 152));
    for _ in 0..3 {
        p.advance(89.0 / 30.0).unwrap();
        assert_eq!(p.frame, 152);
        assert!(p.playing);
        p.advance(1.0 / 30.0).unwrap();
        assert_eq!(p.frame, 63);
    }
}

#[test]
fn original_idle_clips_loop_past_authored_stop() {
    for (json, end) in [(ZOMBIE, 62), (PLANT, 30)] {
        let mut p = AnimationPlayer::new(Arc::new(import_pam_json(json).unwrap()));
        p.play("idle", true).unwrap();
        assert_eq!(p.end_frame, end);
        for _ in 0..(end + 1) * 3 { p.advance(1.0 / 30.0).unwrap(); }
        assert_eq!(p.frame, 0);
        assert!(p.playing);
    }
}

#[test]
fn original_attack_and_death_remain_one_shots() {
    let mut p = AnimationPlayer::new(Arc::new(import_pam_json(PLANT).unwrap()));
    p.play("attack", false).unwrap();
    p.advance(5.).unwrap();
    assert_eq!(p.frame, 61);
    assert!(!p.playing);
    assert_eq!(p.drain_events().iter().filter(|e| e.name == "use_action").count(), 1);
    let mut z = AnimationPlayer::new(Arc::new(import_pam_json(ZOMBIE).unwrap()));
    z.play("die", false).unwrap();
    z.advance(5.).unwrap();
    assert_eq!(z.frame, 466);
    assert!(!z.playing);
}

#[test]
fn actual_torso_matrix_uses_correct_rotation_direction() {
    let z = import_pam_json(ZOMBIE).unwrap();
    let m = z.main.frames[0].layers.iter().find(|(i, _)| *i == 53).unwrap().1.transform;
    // The original torso's first matrix has a negative b and positive c.
    // Exact fixed-point coefficients from the v6 wire record, in runtime order.
    assert_eq!(m.a, 56754. / 65536.);
    assert_eq!(m.b, -32767. / 65536.);
    assert_eq!(m.c, 32769. / 65536.);
    assert_eq!(m.d, 56753. / 65536.);
}

#[test]
fn ecs_walk_keeps_advancing_for_normal_and_cone_profiles() {
    let catalog = AnimationCatalog::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")),
        include_str!("../projects/pvz_demo/content/animations/original_combat.toml")).unwrap();
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml")).unwrap();
    let normal = catalog.spawn(&mut game, "base:browncoat", WorldPosition { x: 2000., y: 300. }).unwrap();
    let cone = catalog.spawn(&mut game, "base:browncoat", WorldPosition { x: 2000., y: 500. }).unwrap();
    game.set_animation_sprite_visible(cone, "zombie_armor_cone_norm", true).unwrap();
    for id in [normal, cone] { game.set_direction(id, -1., 0.).unwrap(); }
    let mut wraps = 0;
    let mut last = 63;
    for _ in 0..280 {
        game.step().unwrap();
        let (frame, playing, _, _) = game.animation_state(normal).unwrap();
        assert!(playing && (63..=152).contains(&frame));
        assert_eq!(game.animation_state(cone).unwrap().0, frame);
        assert_eq!(game.logical_animation_state(normal), Some("walk"));
        if frame < last { wraps += 1; }
        last = frame;
    }
    assert!(wraps >= 3, "must complete repeated walk cycles, got {wraps}");
}

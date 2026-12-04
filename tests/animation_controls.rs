//! pre12: animation controls and a real PAM-triggered projectile.
//! Runs headlessly; the Bevy window is only a view of the same Game state.
use pvz2_engine::{
    Game, GameTick, WorldPosition, animation::AnimationPlayer, pam_import::import_pam_json,
};
use std::sync::Arc;

fn peashooter_pam() -> Arc<pvz2_engine::animation::AnimationAsset> {
    Arc::new(
        import_pam_json(include_str!("../projects/pvz_demo/content/animations/peashooter.pam.json"))
            .expect("bundled Peashooter PAM must import"),
    )
}

#[test]
fn animation_pauses_and_resumes_without_losing_frame() {
    let mut player = AnimationPlayer::new(peashooter_pam());
    player.play("attack", false).unwrap();
    player.advance(0.2).unwrap();
    let frame_before_pause = player.frame;
    player.set_paused(true);
    player.advance(10.0).unwrap();
    assert_eq!(player.frame, frame_before_pause);
    player.set_paused(false);
    player.advance(1.0 / 30.0).unwrap();
    assert!(player.frame > frame_before_pause);
    assert!(player.set_speed(f32::NAN).is_err());
    assert!(player.set_speed(-1.0).is_err());
    player.set_speed(2.0).unwrap();
}

#[test]
fn actual_pam_attack_emits_exactly_one_use_action() {
    let mut player = AnimationPlayer::new(peashooter_pam());
    player.play("attack", false).unwrap();
    let mut shots = 0;
    for _ in 0..60 {
        player.advance(1.0 / 30.0).unwrap();
        shots += player
            .drain_events()
            .iter()
            .filter(|event| event.name == "use_action")
            .count();
    }
    assert_eq!(shots, 1, "one attack must produce exactly one action");
    assert!(!player.playing, "the clip must stop at its stop frame");
}

#[test]
fn game_shot_is_spawned_on_pam_event_not_key_command() {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))
        .unwrap();
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))
        .unwrap();
    let plant = game
        .spawn("base:peashooter", WorldPosition { x: 460.0, y: 350.0 })
        .unwrap();
    let zombie = game
        .spawn("base:browncoat", WorldPosition { x: 800.0, y: 350.0 })
        .unwrap();
    game.set_direction(zombie, 0.0, 0.0).unwrap();
    game.attach_animation(plant, peashooter_pam()).unwrap();
    game.play_animation(plant, "attack", false).unwrap();

    let hp_before = game.health(zombie).unwrap();
    let mut shots = 0;
    for _ in 0..90 {
        game.step().unwrap();
        for event in game.drain_animation_events() {
            if event.object == plant && event.signal.name == "use_action" {
                shots += 1;
                let projectile = game
                    .fire_projectile(
                        plant,
                        (1.0, 0.0),
                        20.0,
                        450.0,
                        8.0,
                        3.0,
                        Some("physical".into()),
                    )
                    .unwrap();
                assert!(game.is_projectile(projectile));
            }
        }
    }
    assert_eq!(shots, 1);
    assert!(
        game.health(zombie).unwrap() < hp_before,
        "real ECS projectile should hit"
    );
}

#[test]
fn game_animation_control_methods_report_state() {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))
        .unwrap();
    let plant = game
        .spawn("base:peashooter", WorldPosition { x: 460.0, y: 350.0 })
        .unwrap();
    game.attach_animation(plant, peashooter_pam()).unwrap();
    game.play_animation(plant, "idle", true).unwrap();
    game.pause_animation(plant, true).unwrap();
    assert!(game.animation_state(plant).unwrap().2);
    game.set_animation_speed(plant, 1.5).unwrap();
    assert_eq!(game.animation_state(plant).unwrap().3, 1.5);
    game.pause_animation(plant, false).unwrap();
    game.step().unwrap();
    assert!(!game.animation_state(plant).unwrap().2);
}

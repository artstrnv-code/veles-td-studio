//! pre16 public API integration checks: both share the standard ECS simulation.
use pvz2_engine::{Game, GameTick, WorldPosition, movement::Waypoint};

fn game() -> Game {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))
        .unwrap();
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))
        .unwrap();
    game
}

#[test]
fn route_moves_around_corners_and_finishes() {
    let mut game = game();
    let id = game
        .spawn("base:browncoat", WorldPosition { x: 0., y: 0. })
        .unwrap();
    game.set_direction(id, 0., 0.).unwrap(); // path overrides ordinary direction
    game.set_path(
        id,
        vec![
            Waypoint { x: 10., y: 0. },
            Waypoint { x: 10., y: 10. },
            Waypoint { x: 20., y: 10. },
        ],
        false,
    )
    .unwrap();
    for _ in 0..300 {
        game.step().unwrap();
    }
    let position = game.position(id).unwrap();
    assert!((position.x - 20.).abs() < 0.01);
    assert!((position.y - 10.).abs() < 0.01);
    assert_eq!(game.path_state(id), Some((3, true)));
}

#[test]
fn api_path_queue_is_validated_and_applied() {
    let mut game = game();
    let id = game
        .spawn("base:browncoat", WorldPosition { x: 0., y: 0. })
        .unwrap();
    let mut api = pvz2_engine::GameApi::default();
    api.set_path(id, vec![Waypoint { x: 12., y: 0. }], false)
        .unwrap();
    game.apply(&mut api).unwrap();
    assert_eq!(game.path_state(id), Some((0, false)));
    assert!(
        game.set_path(
            id,
            vec![Waypoint {
                x: f32::INFINITY,
                y: 0.
            }],
            false
        )
        .is_err()
    );
    game.clear_path(id).unwrap();
    assert_eq!(game.path_state(id), None);
}

#[test]
fn sine_projectile_moves_perpendicular_to_heading() {
    let mut game = game();
    let shooter = game
        .spawn("base:peashooter", WorldPosition { x: 0., y: 0. })
        .unwrap();
    game.set_direction(shooter, 0., 0.).unwrap();
    let projectile = game
        .fire_projectile(shooter, (1., 0.), 10., 30., 1., 4., None)
        .unwrap();
    game.set_projectile_sine(projectile, 10., std::f32::consts::PI, 0.)
        .unwrap();
    for _ in 0..15 {
        game.step().unwrap();
    }
    let pos = game.position(projectile).unwrap();
    assert!((pos.x - 15.).abs() < 0.1);
    assert!((pos.y - 10.).abs() < 0.2);
}

#[test]
fn no_trajectory_still_fires_straight() {
    let mut game = game();
    let shooter = game
        .spawn("base:peashooter", WorldPosition { x: 0., y: 0. })
        .unwrap();
    game.set_direction(shooter, 0., 0.).unwrap();
    let projectile = game
        .fire_projectile(shooter, (1., 0.), 10., 30., 1., 4., None)
        .unwrap();
    for _ in 0..15 {
        game.step().unwrap();
    }
    let pos = game.position(projectile).unwrap();
    assert!((pos.x - 15.).abs() < 0.1);
    assert!(pos.y.abs() < 0.01);
}

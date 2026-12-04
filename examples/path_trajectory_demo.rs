//! Runtime-only example of a path follower and a curved ECS projectile.
use pvz2_engine::{Game, GameTick, WorldPosition, movement::Waypoint};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml"))?;
    game.definitions
        .add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml"))?;
    let mover = game.spawn("base:browncoat", WorldPosition { x: 0., y: 0. })?;
    game.set_path(
        mover,
        vec![
            Waypoint { x: 20., y: 0. },
            Waypoint { x: 20., y: 25. },
            Waypoint { x: 55., y: 25. },
        ],
        false,
    )?;
    let shooter = game.spawn("base:peashooter", WorldPosition { x: 0., y: 100. })?;
    game.set_direction(shooter, 0., 0.)?;
    let shot = game.fire_projectile(shooter, (1., 0.), 10., 30., 1., 3., None)?;
    game.set_projectile_sine(shot, 10., std::f32::consts::PI, 0.)?;
    for _ in 0..15 {
        game.step()?;
    }
    let mover_position = game.position(mover).ok_or("missing mover")?;
    let shot_position = game.position(shot).ok_or("missing projectile")?;
    println!("Mover: ({:.2}, {:.2})", mover_position.x, mover_position.y);
    println!(
        "Curved projectile: ({:.2}, {:.2})",
        shot_position.x, shot_position.y
    );
    Ok(())
}

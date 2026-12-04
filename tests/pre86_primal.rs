//! Native smoke tests for the new content. Run on a Rust-equipped machine.
use pvz2_engine::{GridPosition, WorldPosition, project::ProjectRuntime};
use std::path::Path;

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_playtest"))
}

#[test]
fn primal_levels_load_and_plants_can_be_placed() {
    for n in 29..=30 {
        let scene = format!("scenes/level_{n}.toml");
        let mut runtime = ProjectRuntime::load_with_scene(root(), Some(Path::new(&scene)), false).unwrap();
        let mut inventory = runtime.inventory().unwrap();
        for (column, name) in ["primal_peashooter", "primal_sunflower", "primal_wallnut", "primal_potato_mine"].into_iter().enumerate() {
            let id = inventory.place(&mut runtime.game, name, GridPosition { column: column as i32, row: 2 }).unwrap();
            assert!(runtime.game.contains(id));
        }
        for _ in 0..180 { runtime.step().unwrap(); }
    }
}

#[test]
fn primal_wallnut_resists_crush() {
    let mut runtime = ProjectRuntime::load_with_scene(root(), Some(Path::new("scenes/level_29.toml")), false).unwrap();
    let nut = runtime.inventory().unwrap().place(&mut runtime.game, "primal_wallnut", GridPosition { column: 2, row: 2 }).unwrap();
    let giant = runtime.game.spawn("gargantuar", WorldPosition { x: 400., y: 160. }).unwrap();
    assert!(runtime.game.damage_from(giant, nut, 1500., Some("crush")).unwrap());
    assert!((runtime.game.health(nut).unwrap() - 600.).abs() < 0.01);
}

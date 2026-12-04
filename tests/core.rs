use pvz2_engine::{Game, GameApi, GameTick, GridPosition, WorldPosition, core::GridGeometry};

const DEF: &str = r#"
id = "test:zombie"
tags = ["plant", "zombie", "hybrid"]
[stats]
hp = 100.0
damage = 10.0
speed = 30.0
"#;

#[test]
fn hybrid_definition_and_damage_commands() {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(DEF).unwrap();
    let zombie = game
        .spawn("test:zombie", WorldPosition { x: 500.0, y: 700.0 })
        .unwrap();
    let mut api = GameApi::default();
    api.set_damage(zombie, 35.0).unwrap();
    api.deal_damage(zombie, 20.0).unwrap();
    game.apply(&mut api).unwrap();
    assert_eq!(game.attack_damage(zombie), Some(35.0));
    assert_eq!(game.health(zombie), Some(80.0));
}

#[test]
fn grid_rounding_does_not_move_entity() {
    let grid = GridGeometry {
        origin_x: 0.0,
        origin_y: 0.0,
        step_x: 100.0,
        step_y: 100.0,
    };
    let position = WorldPosition { x: 488.0, y: 712.0 };
    assert_eq!(
        grid.nearest_cell(position),
        GridPosition { column: 5, row: 7 }
    );
    let center = grid.to_world(GridPosition { column: 5, row: 7 });
    assert_eq!((center.x, center.y), (500.0, 700.0));
    assert_eq!((position.x, position.y), (488.0, 712.0));
}

#[test]
fn movement_is_seconds_based_at_both_tick_rates() {
    for tick in [GameTick::Hz30, GameTick::Hz60] {
        let mut game = Game::new(tick);
        game.definitions.add_toml(DEF).unwrap();
        let id = game
            .spawn("test:zombie", WorldPosition { x: 500.0, y: 700.0 })
            .unwrap();
        let count = if matches!(tick, GameTick::Hz30) {
            30
        } else {
            60
        };
        for _ in 0..count {
            game.step().unwrap();
        }
        assert!((game.position(id).unwrap().x - 470.0).abs() < 0.001);
    }
}

#[test]
fn rejects_duplicate_definition() {
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(DEF).unwrap();
    assert!(game.definitions.add_toml(DEF).is_err());
}

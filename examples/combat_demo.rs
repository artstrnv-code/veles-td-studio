//! Run with: cargo run --example combat_demo
//! Real combat simulation, with a clearly reported pass/fail status.
use pvz2_engine::{
    Game, GameTick, WorldPosition,
    combat::WeaponSpec,
    diagnostics::{CheckReport, verify},
    foundation::GameEvent,
};
use std::process::ExitCode;

fn main() -> ExitCode {
    println!("PvZ2 Engine 0.1.0-pre7 — headless combat demo\n");
    let mut report = CheckReport::new();
    let outcome = (|| -> Result<(), String> {
        let mut game = Game::new(GameTick::Hz30);
        for src in [
            include_str!("../projects/pvz_demo/content/peashooter.toml"),
            include_str!("../projects/pvz_demo/content/browncoat.toml"),
        ] {
            report.check(
                "CONTENT",
                "compile definition",
                game.definitions.add_toml(src),
            )?;
        }
        let plant = report.check(
            "ECS",
            "spawn plant",
            game.spawn("base:peashooter", WorldPosition { x: 0.0, y: 0.0 }),
        )?;
        let zombie = report.check(
            "ECS",
            "spawn zombie",
            game.spawn("base:browncoat", WorldPosition { x: 100.0, y: 0.0 }),
        )?;
        report.check(
            "MOVEMENT",
            "stop actors",
            game.set_direction(plant, 0.0, 0.0),
        )?;
        report.check(
            "MOVEMENT",
            "stop target",
            game.set_direction(zombie, 0.0, 0.0),
        )?;
        report.check(
            "COLLISION",
            "target collider",
            game.set_collider(zombie, 5.0, 5.0, false),
        )?;
        report.check(
            "COMBAT",
            "equip weapon",
            game.configure_weapon(
                plant,
                WeaponSpec {
                    range: 150.0,
                    interval_seconds: 0.5,
                    projectile_speed: 6000.0,
                    projectile_radius: 2.0,
                    projectile_lifetime: 2.0,
                    damage_kind: Some("physical".into()),
                },
            ),
        )?;
        let initial = game.health(zombie).ok_or("zombie has no health")?;
        report.check("TICK", "advance simulation", game.step())?;
        report.check(
            "COMBAT",
            "damage applied",
            verify(
                game.health(zombie) == Some(initial - 20.0),
                "expected 20 projectile damage",
            ),
        )?;
        let events = game.drain_events();
        report.check(
            "EVENTS",
            "attack fired",
            verify(
                events
                    .iter()
                    .any(|e| matches!(e, GameEvent::AttackFired { .. })),
                "missing fire event",
            ),
        )?;
        report.check(
            "EVENTS",
            "projectile hit",
            verify(
                events
                    .iter()
                    .any(|e| matches!(e, GameEvent::ProjectileHit { .. })),
                "missing hit event",
            ),
        )?;
        report.check(
            "EVENTS",
            "damage source",
            verify(
                events
                    .iter()
                    .any(|e| matches!(e, GameEvent::Damage{source: Some(s), ..} if *s==plant)),
                "damage must attribute source",
            ),
        )?;
        Ok(())
    })();
    if let Err(reason) = &outcome {
        eprintln!("[COMBAT] ERROR: {reason}");
    }
    let passed = report.finish();
    if passed && outcome.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

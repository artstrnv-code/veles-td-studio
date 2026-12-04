# VelesTDstudio 0.1.0-pre17 — Lua movement / projectile trajectory bridge

## Scope

Connect pre16 route and sine projectile commands to the existing queued Lua API.
Lua does not directly borrow the ECS World. Commands apply at an explicit boundary
using `Game::apply` or the existing dispatch flow.

## Lua interface

- `engine.set_path(id, {{x1, y1}, {x2, y2}, ...}, looped)`
- `engine.clear_path(id)`
- `engine.set_projectile_sine(projectile_id, amplitude, angular_frequency, phase)`
- `engine.clear_projectile_trajectory(projectile_id)`

`set_path` validates a non-empty finite route before queuing. `set_projectile_sine`
validates finite parameters and applies only to existing projectile entities.
The angular frequency is radians per second, and offsets are perpendicular to
initial travel direction. Without a configured trajectory projectiles fly straight.

The first argument to `set_projectile_sine` is the public **projectile** ID,
not the owner ID. Projectile IDs can be obtained through the existing `spawned`
event, or through a Rust-side call to `Game::fire_projectile`. Directly queued
Lua `fire_projectile` does not return a synchronous projectile ID.

## Verification

Added `tests/lua_movement_trajectory.rs` (four tests) and
`examples/lua_path_demo.rs`. Full Cargo compilation and test execution
must be performed on the target machine if dependencies are unavailable.

Commands:

```powershell
cargo test --test lua_movement_trajectory
cargo run --example lua_path_demo
cargo test
```

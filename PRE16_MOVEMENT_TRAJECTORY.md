# VelesTDstudio 0.1.0-pre16 — Path Movement & Projectile Trajectories

## Added

- `movement::WaypointPath`: deterministic route traversal with multiple corners per tick, optional looping, and completion state.
- `Game::set_path`, `clear_path`, `path_state` and equivalent queued `GameApi::set_path`, `clear_path`.
- Paths are configured with local-coordinate `Waypoint {x, y}` values; for root entities these equal world coordinates.
- Path follower uses the entity's current movement speed and speed-effect multiplier. It overrides ordinary `MoveDirection` while attached.
- `combat::SineTrajectory`: optional displacement perpendicular to the initial heading of an existing ECS projectile.
- `Game::set_projectile_sine` and `clear_projectile_trajectory`; regular projectiles remain straight.
- Tests: `tests/path_trajectory.rs` and standalone unit tests in `src/movement.rs`.
- Headless example: `cargo run --example path_trajectory_demo`.

## Not included

- No arbitrary Lua projectile trajectory callback yet; the current sine is a built-in profile.
- No automatic pathfinding, collision avoidance, or visual route editor.
- No new PvZ-specific mechanics or classes.

## Verification

Rust formatting and ZIP integrity checked. Full Cargo build and Windows runtime integration remain to be checked in the user's environment.

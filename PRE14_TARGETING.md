# VelesTDstudio — pre14 Targeting Runtime

This milestone separates **Detection → Filtering → Selection** from projectile movement.
The engine does not define mandatory Plant, Zombie, Enemy or Tower entity classes.

## Detection

`Detection` is available through `targeting.rs`:

- `all`: no spatial restriction (combine with filters)
- `circle`: distance from source, `radius`
- `line`: oriented strip ahead of source, `dx`, `dy`, `length`, `half_width`
- `rectangle`: centered, axis-aligned `half_width`, `half_height`
- `sector`: forward cone, direction, `radius`, `half_angle` in **radians**

Every geometry is validated: finite numbers, nonnegative sizes, nonzero directions where required.

## Filtering

`TargetingProfile` contains independently composable conditions:

- `require_hostile`: require an allowed directed faction interaction (default `true`)
- optional exact `faction`
- optional `min_health` / `max_health`
- `Game::query_targets_with(source, profile, predicate)` for **arbitrary Rust conditions** on the read-only `TargetCandidate` snapshot
- `Game::set_target_predicate(source, predicate)` / `clear_target_predicate` for automatic weapons that need arbitrary **Rust** conditions
- `LuaRuntime::query_targets_with_lua(&game, source, &profile, "function_name")` for named Lua predicates that receive `{ id, x, y, health, distance_squared, forward }`

Only living non-projectile actors are candidates; the source never targets itself. Existing faction rules still apply when `require_hostile = true`.

## Selection

Built-in orderings: `nearest`, `farthest`, `lowest_health`, `highest_health`, `farthest_forward`.
Tie-break by stable `ObjectId`; deterministic across ECS iteration order.
`Game::query_targets_sorted_by` accepts a custom Rust comparator to override ordering.

## Configuration and automatic attacks

A TOML definition may contain an optional `[targeting]` with `[targeting.detection]`.
If present, automatic `Weapon` attacks use that profile. If absent, the old circular search using `weapon.range` remains unchanged.

```toml
[targeting]
selection = "farthest_forward"
require_hostile = true

[targeting.detection]
kind = "line"
dx = 1.0
dy = 0.0
length = 240.0
half_width = 12.0
```

Runtime entry points:

- `Game::configure_targeting(object, profile)` / `remove_targeting`
- `GameApi::configure_targeting(object, profile)` / `remove_targeting`
- Lua `engine.configure_targeting(object_id, profile_json)` / `engine.remove_targeting(object_id)`; the script action is **queued**, not applied immediately

For Lua-only custom filters, call `LuaRuntime::query_targets_with_lua` from host/game code at a safe boundary; this milestone does not automatically invoke per-entity Lua callbacks during `combat_tick`.

## Tests and demo

```powershell
cargo test --test targeting
cargo run --example targeting_demo
cargo test
cargo run --features graphics --example visual_demo
```

The asset-free sample is in `content/examples/line_turret.toml` and `content/examples/target_dummy.toml`.

## Scope and future work

- **Implemented:** query pipeline, built-in geometries, arbitrary Rust predicates and ordering, explicit Lua predicate adapter, TOML/Rust/queued-Lua configuration, automatic-attack integration, regression tests.
- **Not implemented:** automatic execution of arbitrary Lua predicates during combat ticks (Rust predicates do run during the combat targeting phase); custom projectile paths, sinusoidal movement, intercept prediction and new path movement modes. These are separate systems.
- **Verification:** `rustfmt` syntax/format checks and TOML parsing can be run offline. Full Cargo/Bevy integration is not validated in the packaging environment.

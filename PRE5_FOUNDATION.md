# pre5 Foundation — implementation and integration guide

This is an **uncompiled source release** for Rust/Bevy ECS. It extends pre4 rather
than replacing its formula, level or animation subsystems. It does not contain
Bevy rendering, actual game collision responses or a finished level loop.

## Build on a PC with internet access

```sh
cargo test
cargo run
```

`bevy_ecs = "0.20"`, `mlua = "0.12"`, `toml = "0.9"` and other declared
crates must resolve from Cargo. If a dependency resolution or Rust compile
error occurs, please send the complete console output and Cargo.lock.

## Entity hierarchy

- `Game::spawn(...)` allocates an `ObjectId` and a Bevy entity.
- `Game::spawn_child(definition, parent, LocalTransform)` adds a child.
- `Game::set_parent(child, Some(parent))` re-parents; `None` detaches.
- Transforms are *local* to the parent; root transforms are world transforms.
- `LocalTransform::compose` supports translation, rotation and nonuniform scale.
- `Game::world_transform(id)` returns the composed transform.
- `Game::position(id)` provides world translation.
- Parent cycles are forbidden. Default child deletion policy is `Despawn`;
  a parent's policy may be `Detach` to keep children in world coordinates.
- Bevy `Entity` is not exposed in public mod APIs.

## Movement and ticks

- `Game::step()` processes exactly one simulation tick.
- `Game::advance_seconds(real_dt, max_steps)` performs fixed simulation ticks
  with a retained remainder; `Game::interpolation_alpha()` is available to renderers.
- `MoveDirection` defaults to left (-1,0) for compatibility with pre4 levels;
  movement is normalized and applied to local translation.
- `Acceleration` is optional; it changes scalar speed using the component
  along the movement direction. It is NOT full 2D Newtonian physics.
- Speed modifiers multiply, expire by simulation time and do not depend on FPS.
- `Game::tick_index()` counts completed fixed steps.

## Collisions and events

- Optional collider is a centered, world-axis-aligned rectangle.
- A naive deterministic pair pass emits `CollisionEnter` and `CollisionExit`.
- Sensor flags are stored but currently do not change pair detection.
- This is overlap detection only: no restitution, sliding, sweep/CCD, layer
  masks, contact resolution or damage is triggered automatically.
- Events are queued in `Game` and read using `drain_events()`.
- Animation events remain independently available via `drain_animation_events()`.

## Factions and damage

- `faction = "plants"` or `faction = "zombies"` is read from a definition;
  unspecified objects use `neutral`. Tags do NOT imply a faction.
- Relations are **directed**. Pre5 defaults: plants attack zombies and
  neutrals; zombies attack plants and neutrals; neutrals attack nobody.
- `Game::set_faction_relation` changes rules without modifying objects.
- `Game::damage_from(source, target, amount, kind)` checks the matrix.
- Legacy source-free `GameApi::deal_damage` deliberately bypasses relations
  for scripted environmental effects. It must not be treated as a normal attack.
- `targets_in_range` gives stable nearest-first target IDs; no line-of-sight,
  pathfinding or projectile trajectory is implied.

## Shared command API

New queued commands in Rust and Lua:

```lua
engine.set_faction(id, "plants")
engine.set_direction(id, -1, 0)
engine.set_collider(id, 18, 30, false) -- half width, half height, sensor
engine.set_parent(child_id, parent_id) -- nil detaches
engine.deal_damage_from(source_id, target_id, 20, "physical")
engine.despawn(id)
```

Direct Rust methods include `spawn_child`, `set_child_policy`,
`set_transform`, `set_acceleration`, `set_faction_relation` and
`targets_in_range`. They are not all exposed to Lua yet; spawning from Lua
needs a response-handle command protocol, planned for a later iteration.

## Limitations and next gates

- Full Bevy/Lua compilation was **not run**. Static Rust syntax was checked
  with Rust 1.100.0 `rustfmt`.
- The O(n²) collision pass must be replaced with spatial partitioning before
  large zombie counts or large numbers of projectiles.
- The headless `Game` object is currently the scheduler; a generalized
  Bevy `Schedule`/system-set integration has not been implemented.
- Event bus is an ordered queue, without subscriptions, script event dispatch
  or rollback. Commands are validated but are not yet atomic transactions.
- Animation rendering and asset atlas resolution are still pending.

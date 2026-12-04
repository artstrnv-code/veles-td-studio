# pre35 — Versioned simulation checkpoints

`Game` owns serialization independently of rendering and specific game projects.

```rust
let json = game.save_checkpoint()?;
let mut restored = Game::from_checkpoint(&json)?;
// Or replace the current Game only if loading succeeds:
restored.restore_checkpoint(&json)?;
```

The caller owns disk I/O, atomic file replacement and the save slot UI. Capture only at a quiescent simulation boundary, after the current command batch completes. Format version 1 is JSON. No older checkpoint format existed. A different version is rejected rather than guessed or partially migrated. The maximum input/output length is 128 MiB. This is a trusted local save format, not a network/untrusted-content sandbox.

## Captured state

- Fixed tick rate, tick counter, fractional/backlogged simulation time and next public ID.
- Authored registry in original index order. Live entity authored revisions are retained separately so hot-reloaded definitions do not retroactively change old entities. Definitions are compiled again during restore.
- Scene status, flags, rules, resources, timers, restart source and wave scheduler cursor.
- Public object IDs, transforms, parent links and removal policy, health/attack/movement, resource banks, ability cooldowns, periodic effects, armor, weapon cooldowns, projectile and sine state, colliders and filters, targeting profile and lane.
- Waypoint progress, formula cache, random generator state, faction rules, active contact/trigger pairs.
- Baked animation asset and complete player/controller state, sprite visibility, draw list and undrained animation/domain event queues. Current implementation repeats a baked asset per saved player; no external PNGs or atlas images are embedded.
- Named Lua targeting filters (names only).

On restore, Bevy entity handles are newly allocated, while ObjectId values and the saved allocator state are restored exactly. The host must discard handles from the replaced world. No synthetic Spawned or TriggerEnter events are generated; pending queues are restored. The new world is constructed separately and swapped only after successful validation. Structural validation covers schema, definitions, object IDs, parent cycles, contact references, scene/timer/resource invariants, component requirements, paths, abilities, and animation indices. It is not a complete adversarial-input validator.

## External state

The Lua VM (globals, closures, coroutine stacks, per-object behavior state), external GameApi command queues, graphics resources and host-owned controllers are not part of Game. Rust targeting closures cause save to return an error instead of silently dropping them. Lua targeting names require a compatible Lua runtime and restored external script state before stepping. Restoring an active scripted session exactly requires an explicit project script state contract; not implemented in this version.

Object and event semantics are the target of deterministic continuation, not byte-for-byte JSON equality (some asset/animation collections use hash maps/sets), cross-platform floating-point replay or identical random draws after a fresh restart with different public IDs.

## Tests

`cargo test --test checkpoints` covers continuation at 30/60 Hz, RNG/cache and live definition replacement, pause/backlog/restart, failed load and closures. Tests are authored but not executed in the editing environment (no Rust toolchain).

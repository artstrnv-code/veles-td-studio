# pre31 — Collision & Trigger API (included in pre32)

`Game` still uses the existing world-axis AABB collider and its offset. The new
`collision.rs` tracks pair transitions in sorted public-ID order. No graphics,
faction names, or game-specific entities are required. Two optional 32-bit masks
control contact detection: `membership` defines the bits of an object, `mask`
defines accepted bits. Both directions must match; the default accepts every
nonzero membership. Zero disables contact. Sensors are directed: if both bodies
are sensors, two trigger events are emitted. Legacy collision events still apply
to all overlaps including sensors.

```rust
use pvz2_engine::collision::CollisionFilter;
game.set_collider(zone, 20., 10., true)?;
game.set_collision_filter(zone, CollisionFilter { membership: 1, mask: 2 })?;
game.set_collision_filter(actor, CollisionFilter { membership: 2, mask: 1 })?;
// After game.step():
let occupants = game.trigger_occupants(zone);
```

Public `Game` operations: `set_collision_filter`, `remove_collider`,
`collision_contacts`, `trigger_occupants`, existing `set_collider`,
`set_collider_offset`. Queued Rust/Lua mutation operations additionally include
`set_collision_filter` and `remove_collider`.

Events: `collision_enter`, `collision_stay`, `collision_exit` (`first`, `second`)
and `trigger_enter`, `trigger_stay`, `trigger_exit` (`sensor`, `other`). Stay is
emitted once per subsequent simulation tick, never on the entry tick. Queries
report the last sampled contacts; filter, offset and transform changes are
observed on the next tick. Removing a collider or despawning an object emits
exits immediately and invalidates cached contacts. Removing a collider also
removes its offset, but retains the object's filter. Dead objects with retained
colliders remain detectable until explicitly removed (death is not despawn).

```lua
engine.set_collision_filter(zone, 1, 2)
engine.on('trigger_enter', function(e)
    -- e.sensor and e.other are public object IDs
    -- project-specific effects may be queued here
end)
```

Limits: discrete AABB sampling, O(n²) pair scan; no physical response, rotated
shapes, multiple colliders per object or continuous sensor sweep. Collision
filters/sensor flags do not change the separate existing projectile damage
pipeline. The original swept projectile test remains intact. Callers should
consume events regularly to avoid accumulating stay events.

Verification: four integration tests added; see `tests/collision_triggers.rs`.
Rust toolchain unavailable in packaging environment; tests not executed.

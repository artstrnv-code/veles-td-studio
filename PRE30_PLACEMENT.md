# pre30 — Universal placement

Optional headless TD toolkit (`src/placement.rs`), independent of rendering,
combat, project definitions and Bevy entity storage. Free-form worlds still work
without a grid. Uses existing public `GridPosition`, `WorldPosition`, `ObjectId`.

## API

- `GridLayout::new(columns, rows, left, top, cell_width, cell_height)` validates
  bounded rectangular geometry. `cell_at`, `center`, `contains`, `right`, `bottom`,
  `rows`, `columns` expose coordinate conversion. Left/top inclusive, right/bottom
  exclusive. Negative world origins and fractional cell sizes are supported.
  Non-finite and numerically collapsed cells are rejected.
- `PlacementGrid::new(layout)` creates an independent sparse grid.
- `add_layer(name)` registers a named layer. Objects on different layers do not
  conflict. An object has at most one placement per grid.
- `Footprint::single(cell)` or `Footprint { anchor, width, height }`: rectangular
  footprint with top-left anchor. Sizes are positive cell counts.
- `can_place(layer, footprint)` checks all cells without mutation.
- `place(object, layer, footprint)` registers an existing object ID logically;
  rejects duplicate IDs, out-of-bounds, blocked and occupied cells atomically.
- `occupant(layer, cell)`, `placement(object)`, `iter()` query occupancy and reverse
  index. Iteration order is ascending ObjectId.
- `set_blocked(layer, cell, bool)`, `is_blocked`: per-layer cell restrictions.
  Blocking an already occupied cell is rejected.
- `relocate(object, layer, footprint)` moves/resizes/changes layer atomically;
  overlap with the object's own old footprint is legal. Failed moves preserve
  the old placement.
- `remove(object)` releases the complete footprint, not the ECS entity.
- `retain(predicate)` releases placements failing the caller's liveness policy
  and returns removed IDs in ascending order.

All invalid operations return typed `PlacementError`, with no partial mutations.
Limits: 4096 cells per axis, 65,536 cells per single footprint. The empty grid is
sparse; no allocation proportional to the board area is required. These are
implementation safeguards, not TD gameplay rules.

```rust
use pvz2_engine::{GridPosition, api::ObjectId,
    placement::{GridLayout, PlacementGrid, Footprint, PlacementError}};

fn example(id: ObjectId) -> Result<(), PlacementError> {
    let layout = GridLayout::new(12, 8, 0., 0., 64., 64.)?;
    let mut grid = PlacementGrid::new(layout);
    grid.add_layer("structures")?;
    grid.add_layer("decorations")?;
    let shape = Footprint {
        anchor: GridPosition { column: 2, row: 3 },
        width: 2, height: 2,
    };
    grid.can_place("structures", shape)?;
    grid.place(id, "structures", shape)?;
    grid.remove(id);
    Ok(())
}
```

## Board adapter

`BoardLevel` now delegates coordinate conversion, occupancy and cleanup to the
shared module. The existing TOML schema, BoardGeometry fields, PlantResult and
public board methods are preserved. Existing demo uses a single `plant` layer,
1x1 footprints and a level-local ResourceBank. A planting request checks bounds,
occupancy and funds, spawns/attaches the actor, commits placement, then pays.
Failure rolls back the entity and, if reserved, its footprint. Existing combat
controller removes despawned participants on its next step. Cleanup runs after
combat and before planting so a removed/dead actor never blocks replacement.

Board-specific sun, wave, plant and zombie rules remain in the prototype adapter.
The generic placement API does not know about them. Animation anchor offsets and
lane assignment remain in BoardLevel. Board validation now also rejects collapsed
geometry and non-finite derived actor origins. No changes to gameplay content,
PAM, textures, economy or waves.

## Boundaries / future work

The grid is logical occupancy, not an ECS transform or collider. `relocate`
does not move the entity, `place` does not spawn it, and `remove` does not despawn
it. Entity lifecycle synchronization is explicit (`retain`); BoardLevel performs
it automatically at the stated points, standalone clients choose their policy.
Cross-layer dependencies, nonrectangular footprints, Game-owned grid registry,
Lua commands and persistence are not included in this increment. Existing
unbounded `core::GridGeometry` is unchanged.

## Verification

Eight new placement tests and two board regression tests added. Tests cover
fractional/negative geometry, exclusive edges, invalid geometry, atomic placement,
layer/scoped isolation, blocking, atomic relocation, stable lifecycle cleanup,
malformed inputs, replacement before the next tick and rollback on setup failure.
Rust compilation and test execution pending: no Cargo or rustc in build environment.

```powershell
cargo test --test placement
cargo test --test board_level
cargo test --test resources_timers
cargo test
cargo run --features graphics --example original_pam_combat
```

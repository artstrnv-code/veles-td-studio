# pre38 — Game-owned placement

Optional grid, one per Game/world. A game without a grid continues to work. PlacementGrid from pre30 remains usable independently as a toolkit. Game exposes a read-only reference to its grid and validates object IDs for mutations. Placing an object never spawns, moves, or changes its ECS transform. Grid coordinates and world coordinates can be converted by GridLayout; a project chooses the sprite anchor and any physical motion. No automatic transform-to-grid synchronization.

## Rust API

```rust
use pvz2_engine::{Game, GameTick, GridPosition, WorldPosition, placement::{GridLayout, Footprint}};

let mut game = Game::new(GameTick::Hz30);
game.configure_placement(GridLayout::new(12, 8, 0., 0., 64., 64.)?)?;
game.add_placement_layer("structures")?;
// Register a definition before spawning it.
// let actor = game.spawn("project:tower", WorldPosition { x: 32., y: 32. })?;
// game.place_object(actor, "structures", Footprint::single(GridPosition { column: 0, row: 0 }))?;
```

- `placement_grid()` returns `Option<&PlacementGrid>` for queries (`occupant`, `can_place`, `layout`, `placement`, `iter`, `layers`, `blocked_cells`).
- `configure_placement`, `add_placement_layer`, `set_placement_blocked`, `place_object`, `relocate_object`, `unplace_object` are validated mutations. Reconfiguring an existing grid is rejected. Unplacing a present but unplaced object returns `false` without despawning it.
- `GameApi::placement(PlacementCommand)` queues the same six operations. `Game::apply` executes in order. Each placement/relocation is atomic; a whole command batch is not transactional, consistent with earlier GameApi behavior. Lua mutators enqueue and do not report world-level validation until apply.

## Scene TOML

Optional authored layout and layers, validated in the staged world before a scene replaces the current one:

```toml
id = "arena"
[placement]
layers = ["ground", "structures"]
[placement.layout]
columns = 12
rows = 8
left = 0.0
top = 0.0
cell_width = 64.0
cell_height = 64.0
```

Restart recreates the authored layout/layers; runtime placements, block rules and layers are reset. A grid configured solely at runtime must be reconfigured by the project after restart. SceneSource has a new optional `placement` field (Rust struct literals need to provide it); existing TOML without placement remains valid.

## Lua API

```lua
engine.placement_configure(12, 8, 0, 0, 64, 64)
engine.placement_add_layer("structures")
engine.placement_block("structures", 3, 2, true)
engine.placement_place(actor_id, "structures", 0, 0, 2, 1)
engine.placement_relocate(actor_id, "structures", 1, 0, 2, 1)
engine.placement_remove(actor_id)
```

Coordinates are zero-based. Snapshot at `engine.scene_state.placement` (nil without grid) contains geometry, `layers[name].blocked` (list of `{column,row}`), and `objects[id]` (layer, column, row, width, height). It is detached and refreshed at existing scene synchronization boundaries, not updated synchronously by queued commands. Direct Lua mutation of the table does not change the world.

## Board and checkpoints

BoardLevel now installs a grid in Game at construction and uses it for planting and occupancy. Constructor changed to `BoardLevel::new(config, &mut game, catalog, tick)`; the graphics example and tests have been updated. `Game` automatically releases cells immediately on death/despawn, so BoardLevel no longer polls stale occupancy. Board-specific economy, scene rules and combat lane logic remain in their original controllers. The board still owns its separate SceneRuntime; this release removes duplication of placement only.

Game checkpoint v2 includes grid layout, named layers, blocked cells and footprints. Restore rebuilds sparse occupancy through the validated PlacementGrid API, rejects missing/dead IDs and stages the complete Game before replacing the current one. v1 Game saves are accepted with no grid; legacy contacts with dead entities are closed on migration. Board session v2 stores the grid only in Game; v1 board sessions migrate their separate grid into Game. Backward loading of new saves by pre36 is not supported. Runtime Lua state remains outside the checkpoint.

## Verification

Eight new tests in `tests/lifecycle_placement.rs` and one board migration test cover the new behavior. Compilation and execution remain pending (no Cargo/rustc in the editing environment).

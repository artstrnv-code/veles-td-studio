# VelesTDstudio 0.1.0-pre15 — Lua Target Filters in Automatic Combat

## Purpose

Extends the existing `Detection → Filter → Selection` pipeline. A host or mod script can
assign a **named Lua global function** to any entity with an automatic weapon. The callback
receives a read-only candidate snapshot and returns `true` or `false`. Built-in geometry,
faction and health filters still apply before the Lua callback; built-in ranking runs afterward.

## API

Rust:

- `Game::set_lua_target_predicate(source, "predicate_name")`
- `Game::clear_lua_target_predicate(source)`
- `Game::step_with_lua(&runtime)`
- `Game::advance_seconds_with_lua(elapsed, max_steps, &runtime)`
- Queued `GameApi::set_lua_target_predicate` and `clear_lua_target_predicate`

Lua (commands are queued until applied to the `Game`):

```lua
function only_near(t)
    return t.x < 60
end
engine.set_target_predicate(turret_id, "only_near")
-- later: engine.clear_target_predicate(turret_id)
```

Candidate fields: `id`, `x`, `y`, `health`, `distance_squared`, `forward`.

## Behaviour and safeguards

- Lua only sees snapshots; it does not borrow the ECS world or mutate it directly.
- Default `Game::step()` remains unchanged for games with no active Lua target filters.
- An armed Lua-targeting weapon called through `step()` fails explicitly with a script error
  before modifying the tick; the host must call `step_with_lua`.
- Callback failure or return value of the wrong Lua type returns `GameError::Script` instead of
  silently allowing the shot.
- Existing registered Rust target predicates are combined with Lua conditions.
- Despawning an entity unregisters its Lua target predicate.
- Identifier validation prevents arbitrary Lua expression execution through a name.

## Test and example

```powershell
cargo test --test lua_auto_targeting
cargo run --example lua_targeting_demo
cargo test
cargo run --features graphics --example visual_demo
```

## Current limits

- The caller must pass the same Lua runtime each simulation step. The engine does not own it.
- Lua predicates are executed during target selection on simulation ticks, not in render updates.
- Dynamic callback errors do not provide a full transactional rollback of any earlier work in
  that tick. As with other scripted commands, invalid scripts should be tested before release.
- Custom projectile trajectories and movement paths are **not** implemented by this milestone.
- Full Cargo compilation cannot be confirmed without cached dependencies. The source archive
  is validated structurally and Rust syntax is checked by rustfmt.

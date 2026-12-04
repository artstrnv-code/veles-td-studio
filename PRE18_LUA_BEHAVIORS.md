# VelesTDstudio 0.1.0-pre18 — Entity Lua behaviors

`pre18` adds opt-in per-entity Lua callbacks, without making ECS components or
Bevy entities visible to scripts. It builds on the existing `LuaRuntime`,
`GameApi` queue and global `engine.on(event, callback)` event bus.

## Register callbacks

```lua
engine.bind_behavior(object_id, {
    on_spawn = function(ctx)
        print("created", ctx.id)
    end,
    on_update = function(ctx)
        -- ctx.dt = fixed seconds per tick, ctx.tick = current tick index
        -- All engine commands are queued until after the callback batch.
        engine.set_direction(ctx.id, 1, 0)
    end,
    on_despawn = function(ctx)
        print("removed", ctx.id)
    end
})

-- Optional manual detach, without despawning the entity:
engine.unbind_behavior(object_id)
```

`ctx` has fields `id`, `tick`, `dt`. `on_update` executes once per
`Game::step_scripted(&lua)` for every live registered object, in numeric
`ObjectId` order. Spawn/despawn hooks are triggered by real game events.
`on_despawn` unregisters its behavior automatically.

## Runtime integration

- `Game::step_scripted(&lua)` executes one fixed-rate simulation tick, delivers
  global events and object behaviors, then applies all Lua commands.
- `Game::dispatch_script_events(&lua)` processes the current event batch and
  object updates without stepping; useful after an explicit `Game::despawn`.
  It does not invoke `on_update`, which is reserved for actual scripted ticks.
- `Game::advance_seconds_scripted(elapsed, max_steps, &lua)` runs catch-up
  ticks with the same ordering.
- Existing `Game::step`, `Game::step_with_lua`,
  `Game::dispatch_lua_events` remain unchanged.

## Ordering and errors

1. One ECS simulation step runs.
2. Existing `engine.on` event handlers receive the event snapshot.
3. Entity `on_spawn` / `on_despawn` callbacks are dispatched in event order.
4. Entity `on_update` callbacks run for live objects in ID order.
5. Commands queued from Lua are applied via the public `GameApi`.

A Lua callback error **prevents queued commands from being applied**, clears
pending Lua commands and restores the event batch for recovery. Changes to
ordinary Lua variables are not rolled back; neither is the ECS tick that
already ran. The runtime remains single-threaded and synchronous.

Bindings belong to a `LuaRuntime` instance, not to saved content definitions;
a future project/scene serializer will need to persist their source or binding
configurations. This release does not implement project serialization or per
entity isolated Lua VMs.

## Checks (Windows)

```powershell
cargo test --test lua_entity_lifecycle
cargo run --example lua_lifecycle_demo
cargo test
```

The bundled project archive uses the same `pvz2_engine/` root folder as earlier
releases for update-in-place compatibility.

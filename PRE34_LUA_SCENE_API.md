# pre34 — Lua Scene API

Lua continues to enqueue the same `GameCommand` variants as Rust through `GameApi`. Scene commands have no ECS object target. They participate in the existing callback isolation and command-discard paths. All functions below enqueue operations; they do not return a committed balance or a success signal for later application.

| Lua function | Meaning |
|---|---|
| `engine.scene_pause(paused)` | Pause/resume |
| `engine.scene_finish(victory)` | Finish with victory (true) or defeat (false) |
| `engine.scene_set_flag(key, value)` | Set a named Boolean fact |
| `engine.scene_define_resource(key, initial, capacity)` | Define a scene-scoped resource |
| `engine.scene_credit(key, amount)` | Credit, clipped to capacity |
| `engine.scene_spend(key, amount)` | Spend; insufficient amount fails without changing that resource |
| `engine.scene_start_timer(key, seconds, repeat)` | Start a one-shot or periodic timer |
| `engine.scene_cancel_timer(key)` | Cancel a timer |
| `engine.scene_pause_timer(key, paused)` | Pause or resume an individual timer |
| `engine.scene_restart_timer(key)` | Reset a timer to its original period (preserves pause state) |

Duplicate resources/timers and unknown keys on modification are errors. Durations are positive finite seconds, rounded up to integer simulation ticks. Resource values are unsigned integers on the Rust side; use values representable exactly by Lua numbers for reliable script-side arithmetic.

## Snapshot

`engine.scene_state` is a detached table refreshed by Game before event dispatch and Lua-supported simulation ticks. It is not a live accessor and changing its fields does not mutate the world. In a callback batch, queued commands are not visible in the snapshot until applied and the next refresh occurs. Standalone `LuaRuntime::run` users call `lua.sync_scene(&game)` first when a snapshot is needed.

Fields: `id`, `status` (lowercase), `ticks`, `tick_hz`, `elapsed_seconds`, `pending_spawns` (nil if no timeline), `flags[key]`, `resources[key].amount/capacity`, `timers[key].remaining/period/paused/repeat` (tick counts; use `["repeat"]` because `repeat` is a Lua keyword). One-shot timers have already been removed at expiry. Do not mutate the shared callback snapshot; subsequent handlers in the same batch would see your local table changes.

## Events

All existing events are retained. `scene_loaded` (`scene`), `scene_status_changed` (`scene`, `status`) and `scene_timer_elapsed` (`scene`, `key`) include the usual `type` and `tick` fields. Timer events are ordered by key. No `on_update` is invoked for a paused or terminal no-op tick; pending events can still be dispatched. The last real simulation tick still receives updates even if a rule finished the scene on that tick.

```lua
engine.on("scene_timer_elapsed", function(e)
    if e.key == "reward" then
        engine.scene_credit("energy", 5)
    end
end)
engine.on("scene_status_changed", function(e)
    if e.status == "victory" then
        print("Level cleared")
    end
end)
```

After loading/restarting a scene with the Rust API, call `lua.reset_scene_bindings()` before dispatching the new scene events if reusing a VM. It preserves global subscriptions and authored definition factories but removes old entity bindings and queued commands. Use a new VM if global script state must restart too. The `scene_loaded` event does not imply that the old world was individually despawned.

## Verification

```powershell
cargo test --test scenes
cargo test --test board_level
cargo test --test lua_runtime_stability
cargo test
cargo run --features graphics --example original_pam_combat
```

Eight new scene integration tests and one board pause regression test are supplied. Rust/Cargo were unavailable in the editing environment, so these tests are not reported as executed. No separate Lua placement API, Lua scene file loading, save state or full replay system is included in this release.

# pre33 — Scene Runtime & Rules

## Scope

`src/scenes.rs` adds a neutral scene runtime. It has no knowledge of actors from any particular game. `Game` owns one scene, and the existing board example reuses the same runtime type for its external, animated level controller.

### Lifecycle

- `Game::load_scene(SceneSource)` or `load_scene_toml(&str)`: compile an authored scene and stage a replacement `Game`. The existing world remains intact on error, including a spawn/formula error while staging. On success, definitions, faction relations and the monotonic next public ID are carried forward; entities, contacts, paths, controllers, queues of world events, scene timers/resources and tick counters are replaced. `SceneLoaded` precedes initial `Spawned` events. The old world is discarded as a whole, not via individual `Despawned` events.
- `Game::restart_scene()`: load the last successfully installed source again, using the current definition registry. Old IDs remain invalid. The legacy `install_level` API remains additive; it does not register a restartable scene.
- `Game::scene()`: read scene state. `Game::apply_scene_command(...)` and `GameApi::scene(...)` are public mutation interfaces. `GameCommand::target_object()` returns `None` for scene commands; the older `object()` returns reserved `ObjectId(0)` for such commands.
- `SceneStatus`: `Running`, `Paused`, `Victory`, `Defeat`. Terminal states cannot be resumed or changed by a second finish command. Load/restart starts a new scene. Explicit host commands can still mutate objects/resources while paused or finished; it is the simulation clock that stops.
- `step`, all `advance_seconds*` adapters and scripted update hooks respect the scene status. Pausing discards wall-clock backlog; elapsed time during pause is not replayed. Tick-based timers, waves, cooldowns, movement, and animation are frozen. Explicit event dispatch remains possible. A Lua pause/resume request must be applied at a command boundary; paused wall-clock advancement does not poll Lua.

### Authoring model

```toml
id = "arena"
[[objects]]
definition = "demo:actor" # must be registered before load
x = 10.0
y = 20.0

[[waves]]
at_seconds = 3.0
spawns = [{ definition = "demo:actor", x = 100.0, y = 20.0 }]

[flags]
objective_complete = false

[resources.energy]
initial = 10
capacity = 100

[timers.reward]
seconds = 2.0
repeat = true

[rules]
victory = [[{kind = "flag", key = "objective_complete", value = true}, {kind = "resource_at_least", key = "energy", amount = 25}]]
defeat = [[{kind = "elapsed_ticks", at_least = 900}]]
```

All sections except `id` are optional. Initial objects are created in authored order. Waves reuse the existing `LevelTimeline` scheduler (time-zero spawns are created at load). Resources and timers reuse `ResourceBank` and `TimerBank`. Rule groups are OR-of-ANDs: every condition in an inner list must match, and any matching group is sufficient. Empty outer list means no automatic outcome; an empty group is rejected. Conditions are `flag`, `elapsed_ticks`, `resource_at_least`. Missing flags/resources do not match, even a `flag` condition with `value=false` requires an explicit false flag. If victory and defeat match on the same boundary, defeat takes precedence. No implicit meaning is assigned to a flag or resource name. Rules are evaluated after each completed fixed simulation tick, after timer events and before post-tick Lua commands are applied. Therefore a Lua-set flag is visible to automatic rules on the next tick. `Finish` is the explicit immediate alternative.

### Board integration

`BoardLevel` uses `SceneRuntime` for time, resources, timer and outcome state. The demo supplies two project facts (boundary crossed and all waves cleared) to the generic rules. Existing wave, combat and economy settings remain unchanged. The graphical demo uses Space for board pause/resume and R for the existing full demo restart. Board pause blocks placement and freezes the level and battle. The specialized `BoardLevel` is still an external demo controller with its own scene instance, not a `Game::load_scene` project; its own bank/flags/timers are not the generic `Game` scene snapshot. Its `LevelStatus` now aliases `SceneStatus`; `PlantResult` includes `Paused`.

### Limits

- One active scene, host-controlled transitions. No stack, overlays, async streaming, scene editor, or save-game serialization.
- A host using custom external battle controllers or a Lua VM must reconstruct/reset those after a generic scene load. `LuaRuntime::reset_scene_bindings` clears old per-object hooks and queued commands, not global listeners or project factories. A fresh VM is needed for complete script reset. Scene load/restart is Rust-host-only; Lua cannot request arbitrary file loading.
- Entity resource pools, external placement grids and scene resource pools remain distinct. Generic Game still uses historical default faction relations for backward compatibility. This release does not remove the remaining demo-specific code from the crate.
- Public IDs are not reused on restart. Existing formula RNG seeds depend on IDs, so a restart is not a promise of identical random sequences across runs. Full deterministic replay and state serialization are later work.
- The pre-existing command batch is ordered but not transactional on application errors. A successful earlier command is not rolled back when a later one fails. Scene loading itself is staged and non-destructive on failure.

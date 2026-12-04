# pre20 — Lua Runtime fault isolation

## New opt-in mode

`Game::step_scripted_resilient(&lua) -> Result<Vec<ScriptFault>, GameError>` runs
normal ECS simulation and executes entity lifecycle callbacks. A failing
`on_spawn`, `on_update` or `on_despawn`:

- is reported as `ScriptFault { object, hook, message }`;
- has its behavior removed from `engine._behaviors` for subsequent ticks;
- has all queued commands issued by that callback discarded;
- does not interrupt other entity hooks on the same tick.

Commands from preceding successful hooks are preserved, and subsequent hooks
can continue to enqueue their own commands.

`Game::dispatch_script_events_resilient(&lua, run_updates)` is also provided.
Set `run_updates = false` to process pending events without `on_update`.

## Backward compatibility and limitations

The existing `step_scripted` and `dispatch_script_events` retain their strict
fail-fast semantics. Resilient mode is opt-in.

This release does **not** yet isolate errors in global `engine.on` listeners,
project Lua factories, or named target predicates. These failures still abort
the dispatch or tick through the existing `GameError` path. The simulation tick
that preceded a script error is not rolled back.

The Lua VM is not a security sandbox. This release does not implement CPU/time
quotas, memory quotas, or untrusted-script execution guarantees.

## Test on Windows

```powershell
cargo test --test lua_runtime_stability
cargo test
```

## Example

```powershell
cargo run --example lua_resilience_demo
```

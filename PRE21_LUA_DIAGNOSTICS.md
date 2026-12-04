# pre21 — Lua diagnostic dispatch

## Purpose

A new **opt-in** diagnostic dispatch path isolates failures in project factories, global event subscriptions and entity lifecycle handlers. Existing strict/resilient APIs remain unchanged.

### Rust API

```rust
let report = game.step_scripted_diagnostic(&lua)?;
for fault in &report.runtime_faults {
    eprintln!("{} / {}: {}", fault.scope, fault.callback, fault.message);
}
for fault in &report.entity_faults {
    eprintln!("object {} / {}: {}", fault.object.0, fault.hook, fault.message);
}
```

For event-only dispatch without advancing simulation:

```rust
let report = game.dispatch_script_events_diagnostic(&lua, false)?;
```

- `RuntimeFault.scope = "global_event"` identifies a global `engine.on` subscription. `callback` is `event[index]`; `object` is `None`.
- `RuntimeFault.scope = "factory"` identifies the TOML-registered Lua factory; `object` contains the failed object's ID.
- `ScriptDispatchReport.entity_faults` is the existing `ScriptFault` from lifecycle callbacks.
- Failed global listeners are disabled in the current Lua runtime by replacing them with inert callbacks (the Lua array stays dense).
- Failed factories do not bind an entity behavior. Other instances in the batch are initialized independently.
- Each callback's `GameApi` commands are isolated: commands queued by a failed callback are discarded, those of successful callbacks retained. **Lua-local variables, globals and side effects outside GameApi are NOT rolled back.**
- Engine-side errors during `Game::apply` and failures in Lua target predicates during `step_with_lua` remain fatal. This is not a resource/time/memory sandbox; untrusted infinite loops can still hang execution.
- `step_scripted`, `step_scripted_resilient`, `dispatch_script_events`, and `dispatch_script_events_resilient` preserve their previous semantics.

### Test commands

```powershell
cargo test --test lua_diagnostic_runtime
cargo test --test lua_runtime_stability
cargo test
```

### Main files

- `src/scripting.rs`: `RuntimeFault`, `ScriptDispatchReport`, callback command checkpoints, independent factory / global event dispatch.
- `src/core.rs`: `Game::dispatch_script_events_diagnostic`, `Game::step_scripted_diagnostic`.
- `tests/lua_diagnostic_runtime.rs`: isolation and compatibility cases.

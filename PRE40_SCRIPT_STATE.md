# pre40 — Persistent Lua project state

The Game owns explicit JSON data, indexed by scene scope or public object ID.
No Lua handles, code, closures, coroutines or userdata are serialized. Use the
existing queued Game API and tick-boundary snapshots; failed callbacks discard
queued writes under the same rules as other GameApi commands.

## Rust API

- `script_state()` reads all scopes (0 = scene).
- `script_value(scope, key)` reads one value.
- `set_script_value(scope, key, value)` writes; `remove_script_value(scope, key)` removes.
- `GameApi::script_state(ScriptStateCommand)` queues validated writes/removals.
- `None` is scene scope; `Some(ObjectId(id))` is an existing object (including dead).

## Lua API

```lua
local n = engine.state_get(id, 'count') or 0
engine.state_set(id, 'count', n + 1)
engine.state_set(0, 'settings', {enabled=true, levels={1,2,3}})
engine.state_set(id, 'obsolete', nil) -- remove
```

Reads use the last committed snapshot from `LuaRuntime::sync_scene`, called by
script dispatch and scripted ticks. Queued writes are not visible during the same
callback batch; later writes to the same key win. `state_get` returns a detached Lua
value/table, not a mutable Game reference. Host callers using `run` directly must
apply queued commands and sync before expecting updated reads. No implicit atomic
read-modify-write across callbacks; use a single writer or aggregate in a project rule.

Supported values: booleans, signed 64-bit integers, finite numbers, UTF-8 strings,
string-keyed tables, dense 1-based arrays. Empty Lua tables are objects; mixed or
sparse tables and cyclic structures are rejected. JSON null and empty arrays cannot
round-trip through normal Lua tables; use `state_set_json(id,key,json_text)` and
`state_get_json(id,key)` to preserve them exactly. `nil` in state_set removes the key.
Limits: 128 bytes/key, 256 keys/scope, 64 KiB serialized JSON/value, 16 nested levels;
Lua table conversion also uses a conservative traversal budget. The whole checkpoint
retains its existing 128 MiB limit. The snapshot is currently copied at sync boundaries.

State survives death until despawn, and object state is then removed. Scene state
and all object state reset on a new scene/restart. No account-wide persistence.

## Restore

```rust
let mut restored = Game::from_checkpoint(&saved_json)?;
let lua = LuaRuntime::new().map_err(|e| GameError::Script(e.to_string()))?;
// Register the project's script factories via register_project_script and global listeners.
lua.rebind_restored_behaviors(&restored)?;
restored.step_scripted(&lua)?;
```

The helper clears prior behavior bindings and pending Lua commands, syncs state,
then calls registered factories for existing authored objects in public ID order.
Factories must only construct callbacks and must not enqueue commands during
rebinding. It does not synthesize spawn events; pending saved events still dispatch
normally. Factory errors clear the bindings and queue. Register global listeners and
manual bindings separately. Prefer a fresh VM to avoid stale globals. Pending Lua
commands are NOT part of Game checkpoints: save at a committed tick boundary. Local
Lua variables, arbitrary VM mutations, manually bound closures and diagnostic quarantine
state are not restored. The new API enables persistent behavior when scripts opt in.

## Validation

`cargo test --test interactions_state` contains eight tests, including a saved counter
rebound into a fresh VM, deferred writes, rejected requests, callback rollback,
lifecycle cleanup and checkpoint v2 migration. Compilation and execution are not
verified in the release editing environment (no Rust toolchain).

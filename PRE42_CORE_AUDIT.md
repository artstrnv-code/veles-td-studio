# pre42 — Core integration audit and stabilization pass

## Changes

- `Game::new_neutral(tick)` starts with no directed faction rules. `Game::with_faction_relations(tick, relations)` accepts project-supplied rules. Historical `Game::new` retains PvZ demonstration defaults for source and behavior compatibility; new projects should use the neutral constructor. Scene loads carry the supplied relations; checkpoint restore creates a neutral world and restores saved rules.
- `FactionRelations` now uses nested maps; lookups borrow `&str` instead of allocating two strings per attack check. The flattened ordered checkpoint representation is unchanged.
- Transform synchronization builds parent/child adjacency once per traversal and uses an explicit DFS stack. This avoids scanning all entities per node and removes recursive stack growth in this pass. Public child queries, recursive despawn, and repeated full propagation on individual transform edits remain unchanged.
- Automatic Lua and Rust filters reuse the same built-in candidate set. Rust predicate traversal is now sorted by public ID; ranked target selection and Lua callback order retain their original ranking semantics.
- Checkpoint stays v3; the spatial index and transform adjacency are derived and rebuilt, not additional saved data. No content or graphics files changed.

## Remaining findings (not fixed in this release)

| Finding | Scope |
|---|---|
| `BoardLevel` owns another `SceneRuntime`, a wave timeline and an accumulator in addition to `Game` | Requires a coordinated BoardLevel API/session migration; no dual-clock elimination is claimed. |
| `Game::new` still chooses demo faction defaults | Compatibility shim; move callers to project configuration before removing. |
| `AnimatedBattle` maintains separate combat scheduler state | Needed for the existing animation-driven demonstration; not unified with Weapon scheduler here. |
| Lua VM and closures are not checkpointed | Use pre40 ScriptState; no change. |
| Standalone targeting and Line use exhaustive traversal | Deliberate conservative path. |
| `set_transform` still propagates the whole tree per call; recursive despawn remains | Future incremental hierarchy index/cleanup work. |
| Cargo/rustc unavailable in editing environment | Compilation, Rust tests, graphics and actual performance measurements remain pending. |

## Verification commands

```
cargo test --lib spatial::tests
cargo test --test spatial_core
cargo test --test collision_triggers
cargo test --test lua_auto_targeting
cargo test --test combat
cargo test --test foundation
cargo test --test checkpoints
cargo test
cargo run --features graphics --example original_pam_combat
```

Three spatial unit tests and six integration tests were written, not run. This is a partial stabilization pass, not a certified stable or fully integrated runtime.

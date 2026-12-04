# pre61 — World-aware scene rules

The authored scene format adds three generic conditions; there is no PvZ-specific code in the core rule evaluator.

- `no_pending_spawns`: the authored timeline is exhausted or absent.
- `faction_count_at_most`: `faction`, `count`, optional `include_dead` (false by default). Projectiles are excluded; when `include_dead` is true, dying actors count until despawn.
- `faction_at_or_left_of`: `faction`, finite `x` inclusive; only active non-projectile actors qualify.

Game evaluates these at its existing end-of-tick scene-rule boundary. Old conditions, AND/OR grouping, and defeat priority are unchanged. A standalone `SceneRuntime::evaluate()` has no world context and cannot satisfy the new world conditions. On the scripted host, a Lua despawn is reflected in the next tick's rule check.

Existing checkpoint version is unchanged; no new stored state is needed. Older builds cannot deserialize scene rules containing the new variants. Rust regression tests are in `tests/pvz_playtest.rs`.

# PvZ2 Engine 0.1.0-pre3 — architecture changes

## New blocks

- **Content compilation**: TOML formulas are parsed at load. Dependencies are checked for unknown names and cycles. Definitions are compiled into indexed `PreparedDefinition` entries.
- **Per-entity formula state**: level, mastery, mint, current simulated time, independent seeded RNG, and formula caches. `sample_formula()` explicitly evaluates `on_access` expressions.
- **ECS**: `Resistance`, `SpeedEffects`, and private `InstanceData` components. Definitions are snapshotted per spawned entity (`Arc`), so hot-editing definition sources does not implicitly mutate existing objects.
- **Public Rust/Lua command vocabulary**: set level/mint, typed damage, resistances, add/remove named speed effects. The corresponding operations flow through a command queue; Lua does not access `bevy_ecs::World` directly.
- **Safe definition replacement**: `DefinitionRegistry::replace_toml` compiles a replacement before committing it; existing entities keep the old snapshot. This is a *building block* for hot reload, not file watching or completed live migrations.

## Formula policies

- `auto`: cache stable expressions; sample random/time-based expressions on access.
- `on_spawn`: compute on spawn and preserve that value for the entity.
- `on_change`: cache until level or mint changes.
- `on_access`: resample when requested.

`mastery` is stored but is not yet mutable via the public API. For now the cache invalidation is coarse: changing level or mint invalidates all non-spawn cached results. Dependencies are validated and tracked, but incremental DAG invalidation is not yet implemented. `time` is available to formulas and advances each simulation tick; only explicit sampling re-evaluates time-dependent values. Values used in the standard ECS combat and movement components are sampled on spawn and refreshed when level/mint changes; a formula with `on_access` does NOT cause automatic damage rerolls on every hit yet.

## Typed damage and slowdowns

- Damage type resistance is a property of the target. `100` = immunity; `-150` = 250% incoming damage. No lower bound on vulnerability is imposed.
- Named speed effects multiply (e.g. `0.5 × 0.7 = 0.35`), expire independently using seconds, and do not depend on render FPS. Applying the same key refreshes that key (no accidental double application).
- Resistance applies to damage only, not status application. No collision pipeline, target selection, armor, damage events or death transitions yet.

## Important limitations

**These Bevy/mlua/TOML integration changes are UNCOMPILED and UNTESTED.** Cargo dependencies are unavailable locally. API names and source may need fixes upon first compilation. No Android app, Windows executable, renderer, animation player, file watcher, multi-VM Lua scheduler or packed content format is included.

The pre2 standalone formula compiler is carried forward unchanged. This release does not ship original PvZ2 art, audio or proprietary game data.

## Fixed-tick authored level timeline

`src/levels.rs` compiles explicitly authored waves from TOML into ordered numeric-tick spawn events. Definition references are validated once, timestamps are quantized to the 30/60 TPS mode and identical-time events keep source order. `Game::install_level()` installs the timeline but intentionally does **not** clear an existing scene. `Game::step()` spawns scheduled objects without parsing TOML. This is not yet a full level lifecycle (no victory, flags, plants selection, lane restrictions, wave progression UI, etc.). See `content/first_wave.toml`.

Volatility is tracked transitively: if `attack_damage` references `random_bonus`, an `auto` cache will not accidentally freeze the random dependency. A formula rule can explicitly override this with an `on_spawn` or `on_change` policy.

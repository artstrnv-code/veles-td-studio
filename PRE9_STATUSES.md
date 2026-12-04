# PvZ2 Engine 0.1.0-pre9 — Periodic Status Runtime

## Scope

A reusable fixed-tick damage-over-time (DoT) system is added to the existing status architecture. The existing `SpeedEffects` component is intentionally retained: slowing and other speed modifiers continue to multiply and expire as before. This release does **not** claim to implement every PvZ2 status or animation binding.

## Data model and lifecycle

- `StatusEffects` is an ECS component attached to spawned actors.
- Each target stores an ordered map of named `PeriodicDamage` effects. Names are unique per target; reapplying the same name **replaces the old effect and resets its timers**. Different names are independent.
- Each effect stores optional source handle, typed damage, integer tick interval and remaining tick count.
- `duration_seconds` and `interval_seconds` are quantized **upward** to the nearest fixed simulation tick. At 30 TPS, 0.25 seconds means 8 ticks. The final scheduled hit occurs if its tick coincides with expiry.
- Tick order is movement -> periodic effects -> automatic combat -> collision -> animation. The runtime gathers effects from ECS before applying damage, avoiding mutation of World during query traversal.
- Due hits are sorted by target ID and effect key for repeatability.
- Source/target faction permission is evaluated at **application time**; effects can persist after the source despawns or changes faction. `Damage` events retain the original source handle, even if it no longer exists.
- Resistance is evaluated at each hit against the target's **current** resistance. A dead target receives no additional periodic damage, but its effect timers continue to expire.
- Explicit removal emits `StatusRemoved`; normal timeout emits `StatusExpired`. No event is emitted for a nonexistent key.

## Rust API

```rust
// `source = None` is an environment/world effect; Some(id) checks faction relations.
game.apply_periodic_damage(target_id, Some(attacker_id),
    "mod:burn".into(), 4.0, 2.0, 0.5, Some("fire".into()))?;
game.remove_periodic_damage(target_id, "mod:burn")?;
assert!(!game.has_periodic_damage(target_id, "mod:burn"));
```

`GameApi` offers matching queued methods, and therefore works with the pre8 Lua event bridge.

## Lua API

```lua
engine.apply_periodic_damage(target, source, "mod:burn", 4, 2, 0.5, "fire")
engine.remove_periodic_damage(target, "mod:burn")
engine.on("status_tick", function(e)
    print(e.target, e.source, e.key, e.amount)
end)
```

The `source` and `kind` arguments accept `nil`. Callback commands are applied at the existing safe dispatch boundary. Names: `status_applied`, `status_tick`, `status_expired`, `status_removed`. Every payload includes `type` and `tick`, with specific `target`, `source`, `key`, `amount` fields as applicable.

## Integration checks on Windows

```powershell
cargo test
cargo run
cargo run --example status_demo
```

The example's `TEST SUCCESS` is printed only after checking exactly five periodic hits, 25 damage, and expiration. Nonzero exit code on failure.

## Known limitations

- No status definitions loaded from TOML yet; API-driven creation only.
- No generalized stacking policy, dispel categories, immunity masks, VFX/SFX, or animation binding.
- Movement speed effects still use the older `SpeedEffects` representation and float countdown.
- No transactional rollback of a mixed `GameApi` command batch on runtime errors (pre-existing limitation).
- No complete Bevy/mlua compile in this release environment due to absent Cargo registry packages; run the commands above on Windows.

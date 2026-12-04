# pre72 — Gameplay Pack 2: Armor, Speed and Reinforcements

This is a full source release based on pre71. No Core, Lua host API, GUI, save schema or dependency changes. The only modified production Rust file is `src/lib.rs` (release string). Old four scene files are byte-identical to pre71.

## New content

| Entity | HP | Armor | Speed | Damage per hit |
|---|---:|---:|---:|---:|
| Buckethead | 75 | 250 | 15 | 10 |
| Brickhead | 75 | 420 | 12 | 15 |
| Runner | 55 | 0 | 28 | 8 |
| Berserker | 200 | 0 | 13 (32.5 below/equal 50% HP) | 15 |

Bucket and brick equipment reuse existing original zombie PAM sprites and the generic armor component. Runner and Berserker are custom archetypes, not imports of original PvZ enemy definitions; both use the existing Browncoat animation with different scales. All four opt in to the initial walk animation. Their bite/death logic reuses the original components.

| Plant | HP | Cost | Recharge | Behavior |
|---|---:|---:|---:|---|
| Repeater | 150 | 200 | 5 s | Two ordinary 25-damage peas, 0.18 s configured spacing (six ticks at 30 Hz), 1.5 s attack-start minimum interval |
| Twin Sunflower | 100 | 125 | 3 s | Two separate 25-sun collectibles every 150 ticks (5 s at 30 Hz) |

Temporary art: Repeater is a tinted derivative of the original Peashooter, not its original PAM; Twin Sunflower uses two scaled copies of the existing temporary sunflower animation. Balance is preliminary.

## Lua component API

`burst_attack.lua`: marker starts a burst; persistent per-object state schedules follow-up shots. Each shot uses the existing `engine.fire_projectile` API. Shots go along the lane and may continue after the initial target dies. Death stops future shots. `shots`, `spacing_seconds`, `interval_seconds`, `projectile_speed`, `projectile_radius`, `projectile_lifetime`, `state`, `marker`, and optional `damage_kind` configure the behavior. Timing quantized to simulation ticks; actual cycle also depends on animation duration.

`health_speed.lua`: `threshold`, `multiplier`, `key` configure a keyed speed effect. A short effect refreshes twice per second while health is at or below the threshold; it is removed on healing above threshold. Core multiplies independently named effects, so rage and chill compose. No attack-rate or animation-rate modification.

`produce_object.lua`: optional `count` and `spacing` enable multiple symmetric spawn offsets. Defaults preserve single-object production. `walk.lua`: optional `animation_state` for initial movement clip; defaults preserve previous behavior.

## Levels

| Scene | Name | Enemies | Waves | Choose slots | Starting sun |
|---|---|---:|---:|---:|---:|
| level_05 | Armor column | 16 | 4 | 6 | 600 |
| level_06 | Speed trap | 23 | 4 | 6 | 550 |
| level_07 | Last stand | 42 | 5 | 8 | 850 |

All three offer eight plants; original levels retain their six-card pools, slots, and schedules. No campaign unlock/progression system added. Modern Day background still not included.

## Launch and verification

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest
```

Open level_07 for all cards, or levels 05/06 for separate enemy mechanics.

Lua 5.4 syntax validation, `tools/check_gameplay_pack.lua`, `tools/check_gameplay_pack_2.lua`, `tools/check_pre64_components.lua` passed using the system Lua library. Static TOML, entity reference, animation label, asset path, and atlas bounds checks passed. Four additional Rust integration tests authored in `tests/gameplay_pack_2.rs`, not executed. Old catalog-size assertion updated to 21. Cargo and Rust toolchain unavailable in the authoring environment, so native compile, UI, actual PAM playback and end-to-end level balance remain unverified.

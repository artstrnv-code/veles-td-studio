# pre69–70 — Wall-nut & falling sun

## Usage
Open `projects/pvz_playtest` in Creator and preview either level. Wall-nut has three temporary authored visual states (`idle`, `damaged`, `critical`) selected at 66% and 33% of maximum health. It retains 600 HP, existing collider, cost and cooldown. The graphics are not original PvZ2 resources. The same `health_appearance.lua` can be attached to other entities whose animation catalog supplies the named states. Lua object snapshots now expose `max_health`.

Both levels include a `sky_spawner` logic entity. It reads the current placement layout, spawns its first `sky_sun` at 6 seconds, then every 10 seconds. Columns are distributed deterministically; the falling entity selects a row using its public ID, moves at 90 world units/second, and stops on reaching the target row (within one movement tick). It uses the existing collectible component and temporary sun PNG. Collect by clicking, worth 25 sun; expiry is 300 ticks from spawn (10 seconds at 30 Hz), including falling time. The source can be removed from a scene to disable sky sun. Settings live in `entities/sky_spawner.toml` and `entities/sky_sun.toml`. No new enemy waves or automatic credit. Very tall custom fields may require adjusting speed or lifetime.

`[visual] visible = false` suppresses drawing in Creator Preview, including the debug name and health bar. Default is true. It does not change physics, targeting or object lifecycle. The entity form exposes the flag. No changes to checkpoint format or dependencies. Existing field editor remains available; the original Modern Day background is still not included.

## Verification
- All 29 Lua files compiled for syntax with Lua 5.4; mocked calls checked spawn intervals and shifted grids, landing, health stages and single payment. This is not execution inside the Rust engine.
- All 46 TOML files parsed; PAM JSON parsed and atlas bounds checked.
- Three Rust integration test functions added in `tests/creator_sky_wallnut.rs`; one existing definition-count assertion updated. Cargo/rustc unavailable; Rust compilation, tests and GUI not executed here.

Local checks: `cargo test --test creator_sky_wallnut`, `cargo test --test pvz_playtest`, `cargo test --test creator_playtest_tools`.

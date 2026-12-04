# pre81 — Presentation fixes

Based on pre80 Elemental Gameplay Pack. No new gameplay content.

- Existing 0.90 idle/walk animation overrides are now 0.95 (+5.56% compared with pre80). Attack, Plant Food, death, simulation frequency, and interpolation behavior remain unchanged.
- Sun and sky_sun visual scales are 0.44 (previously 0.52, -15.38%). Pointer hit radius remains 52 world units; resource value and timing are unchanged.
- The powered Shadow Peashooter attack already applied damage and slowdown, but never spawned its ray. The optional `powered_effect` and offsets in `family_attack.lua` create the original `animation4` from the existing `shadowpeashooter_projectile_original.pam.json` on the `use_action` marker. The neutral effect lasts 20 frames at 30 FPS, does not damage or occupy a grid cell, and is also activated by Conceal-mint. It uses the authored beam length and muzzle offsets; dynamic fitting to custom field lengths is not implemented.
- No Core, Lua host API, renderer or original PAM/atlas changes. Rust changes only ENGINE_RELEASE.

## Verification

All 62 Lua files parsed by Lua 5.4, nine mock test suites passed, including additional beam tests for aura and mint, marker timing, duplicate events, interruption and normal attack. 137 TOML files, 1983 atlas regions, and all animation mappings/scene entity references passed validation. Original ray frames were rendered offline to identify the correct clip. Rust compilation and interactive gameplay have not been tested in this environment.

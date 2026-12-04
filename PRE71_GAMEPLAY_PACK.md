# VelesTDstudio 0.1.0-pre71 — Gameplay Pack 1

This is a full source release based on pre70, not a patch. The simulation Core,
public Lua command bridge, persistence, combat, movement, placement and
animation implementation are unchanged. Only the graphical Preview host and
release identifier changed in `src/`. All gameplay content is project-local.

## Launch

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest
```

Open `scenes/level_03.toml` for the six-slot test level; save changes before
Preview. Levels 01 and 02 retain their original wave schedules, economy and
three Choose slots, but offer all six cards. Level 04 has four slots.

## Plants

| Entity | Sun | Health | Cooldown (seconds) | Behavior |
|---|---:|---:|---:|---|
| Peashooter | 100 | 150 | 5 | Existing 25-damage Core projectile |
| Sunflower | 50 | 100 | 5 | Existing production and collection |
| Wall-nut | 50 | 600 | 12 | Existing health-dependent appearance |
| Potato Mine | 25 | 100 | 15 | 12 s preparation; proximity detonation; damage 1800 |
| Cherry Bomb | 150 | 300 | 30 | 1 s fuse; rectangular area damage 1800 |
| Snow Pea | 175 | 150 | 5 | Ice bolt on the existing animation marker |

All values are provisional playtest values, not a reproduction of official
PvZ 2 balance. `snow_bolt.toml` defines impact damage (25), speed (240 world
units/sec), lifetime (4 s), movement multiplier (0.5) and duration (5 s).
Repeated hits refresh the same named speed effect instead of stacking it.
Cold applies to movement, not bite or animation speed. The Core applies
armor/resistance/health logic to the hit. A bolt has a separate directed
faction so enemies do not target it as a plant.

## Reusable Lua components

- `explosive.lua`: timer or proximity trigger, configurable arming time,
  rectangular area, proximity radius, target faction, damage kind,
  optional armed animation and effect definition. Damage reads the plant stat.
  Stable victim ordering, no friendly damage in the authored configuration.
  Removes its own entity after the explosion, freeing the grid cell.
- `ranged_attack.lua`: optional `projectile_definition` spawns a normal
  authored entity at the existing attack marker; original Core shot path
  stays unchanged when unset.
- `status_projectile.lua`: uses the Core's movement and configured target
  detection, then applies named speed effect and damage. At 240 units/s and
  30 Hz the bolt travels 8 units per tick; the current hit envelope is 18
  units longitudinally, 20 laterally. This is discrete target detection, not
  the swept collision implementation of built-in projectiles. Adjust the
  detection envelope if modifying speeds; fast motion is not guaranteed.
- `lifetime.lua`: timed removal of transient visual entities.

The HUD is driven by existing snapshots and the authored spawn schedule.
The bar means scheduled arrivals, not kills or full level completion.
Debug labels and HP bars can be enabled separately. Static texture scale
is honored, and the two optional script-state keys `visual_highlight_until`
(global simulation tick) and `visual_highlight_color` (RGB array) draw a
temporary outline. They are host-side presentation conventions, not new
Core capabilities. The Inventory view schema remains unchanged.

## Visual resources

Snow Pea is a temporary recolor of the existing Peashooter PAM and atlas,
not the original Snow Pea asset. Potato Mine, Cherry Bomb and explosion
frames are temporary authored raster assets with PAM-compatible timelines.
Existing original artwork and older temporary graphics are unchanged.
The original Modern Day background is not included; the Field Layout
Editor from pre68 remains available for local import. No external
graphics download is required to open these test levels.

## Validation

- Python TOML parser: all 54 TOML files.
- Lua 5.4 parser: all 32 project Lua files.
- Lua 5.4 mock API tests: arming, proximity, target filters, fuse,
  single impact, named slow, expiry, animation marker and effect cleanup.
- All 15 entities, all four scene inventory lists and spawn definitions,
  component paths, 132 atlas regions, and 8 animation catalog profiles
  statically checked.
- `cargo test --test gameplay_pack` provides 4 real engine integration
  tests. Cargo/rustc are not installed in the authoring environment;
  these tests, compilation, graphical preview, playthrough and runtime
  performance have NOT been verified here.

```powershell
cargo test --test gameplay_pack
cargo test --test pvz_playtest
cargo test
```

Optional mock test if a standalone Lua 5.4 executable is installed:

```powershell
lua tools/check_gameplay_pack.lua
```

The next check should be the actual game on the user's PC, not synthetic
load benchmarking.

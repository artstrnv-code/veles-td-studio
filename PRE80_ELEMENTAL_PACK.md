# pre80 — Elemental Gameplay Pack

Base: pre79 Animation Polish. No Core, Engine API or renderer changes. The only Rust change is the release identifier.

## Plants

| Plant | Sun | HP | Cooldown | Family |
| --- | ---: | ---: | ---: | --- |
| Electric Peashooter | 200 | 300 | 5 s | Fila |
| Lightning Reed | 125 | 300 | 5 s | Fila |
| Electric Blueberry | 150 | 300 | 45 s | Fila |
| Fire Peashooter | 175 | 300 | 5 s | Pepper |
| Torchwood | 175 | 2000 | 5 s | Appease |
| Pepper-pult | 200 | 300 | 20 s | Pepper |
| Fila-mint | 0 | 100000 | 85 s | Fila |
| Pepper-mint | 0 | 300 | 85 s | Pepper |

First-level stats, family assignments and applicable mint bonuses come from the supplied original RSB. Relevant source records are preserved in `projects/pvz_playtest/reference/elemental_rsb_properties.json` (PLANTPROPERTIES, PLANTTYPES, PLANTLEVELS, PLANTPOWERUPS). Existing plants and waves retain their pre79 base stats.

## Reusable components

* `elemental_projectile.lua`: direct swept contact, optional piercing, nearby electrical pulses, conversion at a Torchwood, optional splitting. Ordinary Peashooter/Repeater shots are now authored projectiles, including their ordinary Plant Food peas. Snow bolts retain their prior targeting/slow component and gain an opt-in Torchwood conversion.
* `elemental_attack.lua`: animated attacks, shared Plant Food charge reservation, marker-based firing, scheduled projectile volleys, chains and fire pulses.
* `torchwood.lua`: persistent blue flame, contact damage, death burst, family-aware bonuses.
* `homing_cloud.lua`: target selection, waypoint pursuit, hit limits and lifetime. Used by Electric Blueberry and Lightning Reed Plant Food.
* Existing `shadow_projectile.lua`, `power_mint.lua` and `burst_attack.lua` gain optional behavior while retaining old defaults.

The eight new plants use original PAM data and textures. The importer also brings in original projectile and effect PAMs. Card pictures are generated from those animations, not separately illustrated. Attack launch uses original `use_action` markers; the pre79 visual interpolation and idle-speed settings remain unchanged.

## Playtest

- `level_14.toml` — High Voltage: eight available cards; electric family.
- `level_15.toml` — Playing with Fire: twelve available cards, ten slots; test Torchwood with Peashooter, Repeater, Snow Pea and Fire Peashooter. Both new levels reuse the level 13 wave schedule as a test fixture. All 13 existing scenes remain byte-identical.

Run `cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest`.

## Limits

Not a pixel-perfect port. Lightning hit effects are local, rather than a dynamically stretched bolt linking each target. Cloud targeting uses deterministic strongest/nearest selection, not the original weighted random targeting; electrical sub-orbs spread across lanes. Fire/mint pulses use authored effects, not the original particle pipeline. Pepper-pult targets an authored landing point, and Pepper-mint uses a three-row pulse. No frozen-plant thawing system, mint invulnerability, or mint cooldown reset. Torchwood converts ordinary pea/repeater/ice/fire shots, not every original projectile type (e.g. giant peas, Tumbleweed); converted shots use the new definition's damage and current family bonus rather than carrying the exact original in-flight damage. Fire removes chill and mint_chill speed effects, not every type of stun. Plant Food and mint effect timings are approximations where original rules require unavailable systems. No metaprogression changes. Original PAM rendering quality still needs interactive tuning.

## Validation

Lua 5.4 syntax and nine mocked API test suites passed. TOML parsed, texture bounds and all catalog labels validated; ZIP integrity checked. Rust toolchain unavailable in this environment, so native compile, real engine integration, playthrough and performance have not been verified.

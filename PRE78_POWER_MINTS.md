# pre78 — Power Mints / Family Boosts

## Scope

Seven playable mints for all seven families currently represented by playable plants. The original complete 14-family catalogue, the plant-to-family mapping and original mint level tables are in `projects/pvz_playtest/reference/mint_rsb_properties.json`, decoded from PLANTFAMILYTYPES.RTON, PLANTTYPES.RTON, PLANTPROPERTIES.RTON and PLANTLEVELS.RTON in the supplied split RSB. No meta progression added. Other seven mints are deferred until their families have gameplay content.

All new mints cost zero sun and have a level-1 85-second recharge. Lifetimes are from the level-1 data (not the generic 30-second property default). No old scene configuration is changed. New test scenes level_12 and level_13 contain mints.

## Project API

`mint_member.lua` publishes a family and reads live, unexpired, same-team sources. On transition it calls the already-existing `engine.set_mint(id, active)` which refreshes the formula-derived stats. Overlapping sources extend the expiry, not the magnitude; removal and expiration restore unboosted stats. `latch = true` samples the active boost for launched authored projectiles, `source_faction` can specify the source team. A visual highlight uses the existing preview state.

Example:

```toml
[components.mint_member]
family = "Appeasemint"
[formulas]
damage = "25 + 120 * mint"
```

`power_mint.lua` starts on a placed mint, registers a timed source, performs the configured action and frees its cell when the boost ends. The outro animation is a separate visual tail. Actions use the existing engine API. Timing and stats are editable TOML parameters. Intro, loop, outro and icons are derived from original PAM and atlases. Three actions use delays derived from the original intro marker. A generic component handles contact damage on summoned Spikerock. A giant pea splits into six Core projectiles on first impact.

## Effects and current adaptations

- Appease-mint (6 s): three giant peas, 300 damage, six child shots at 100 each; +120 pea damage, +105 Tumbleweed damage and 90% knockback chance. Child projectiles are a small fan with normal projectile rendering; not an exact recreation of the original split pattern. Extra Tumbleweed duplication not implemented.
- Winter-mint (10 s): applies a 10-second slow to zombies already on the board. Snow Pea damage +120; Plant Food bolts +30; a deterministic 25% chance to stun/immobilize instead of the exact original freeze visuals and probability system.
- Enlighten-mint (5 s): six collectible 25-sun objects; Sunflower and Twin Sunflower produce more and faster while boosted (adapted values). Existing base income unchanged.
- Reinforce-mint (8 s): push existing zombies back 90 world units, grants existing Wall-nuts their Plant Food armor for free; temporary +1200 health scaled to current 600 base HP rather than the original +8000 at 4000 HP. New Wall-nuts during boost get temporary health but no free shell. Existing health deficit is preserved on expiry by the formula engine; a severely injured plant can die when the extra health is removed.
- Bombard-mint (6 s): three explosions at 0.5-second intervals; frontmost valid target is chosen deterministically; base explosion damage adapted. Potato Mine arms within one second of planting while boosted, deals 2400 and spawns up to five free-cell clones with Plant Food. Cherry Bomb gets +2400 damage.
- Conceal-mint (6 s): swallows up to six existing zombies (implemented as lethal damage plus original Grimrose effect); powers the six shadow plants globally, separately from Moonflower adjacency; extra shadow attack/poison/sun values are adapted. Real Moonflower neighbor count remains separate and is not fabricated by the mint.
- Spear-mint (6 s): summons up to five permanent level-5 Spikerocks into the rightmost free unblocked cells. Spikerock has original level-5 base HP/damage, attacks at 0.5-second intervals, additional mint damage adapted. It is a ground-hazard faction, cannot be eaten by ordinary zombies, and is not independently selectable in inventory. Full original vehicle/crush and Plant Food behavior not implemented. Laser Bean +180 normal damage, +3200 Plant Food damage.

Power Mint attack values and family-specific coefficients not explicitly provided by the original tables have been adapted to the existing simulation; no claim of exact original balance. References for several family bonuses: PvZ Wiki Appease-mint, Bombard-mint, Winter-mint, Spear-mint, Reinforce-mint and Conceal-mint pages. Plant Food recharge of seed packets, original mint buff VFX, mint invulnerability and all remaining original special cases are not implemented. Highlight is the existing preview indicator. The mints remain ordinary targetable defender entities while active. No Rust host/API edits beyond ENGINE_RELEASE.

## Testing

Run the existing Lua checks and `tools/check_power_mints.lua` under Lua 5.4. The checks use mocked deferred host commands (not full Rust integration). In the supplied environment all these checks passed, including timed expiry, overlap, faction isolation, projectile latching, shadow aura, free armor, blocked-cell avoidance, all seven activation effects and projectile split. Rust compilation and interactive playtesting were not available. Launch normally and open level_12 or level_13.

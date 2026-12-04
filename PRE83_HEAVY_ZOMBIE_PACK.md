# pre83 — Heavy Zombie Pack

Base: pre82 Utility Pack. Rust changes are limited to ENGINE_RELEASE in src/lib.rs. The simulation and Engine API are unchanged.

## Content

- Gargantuar: 3600 HP, 1500 smash damage, one Imp throw at half health while far enough from the house. Authored `smash_left` and `cannon_fire` markers; the two marker labels are merged into their full action clips in the decoded JSON, preserving the actual animation frames and commands. Imp flight is approximated by a descending entity at column 3, then normal walking.
- Arcade Zombie (490 HP): independent pushable cabinet, moves on `use_action`, crushes plants on its route, releases up to five 8-bit zombies every eight seconds. The periodic spawn substitutes for the original music/jam system, which this project does not have yet.
- Medusa (750 HP): pushes a bust-containing stone block, which releases a Bust Head Zombie when destroyed. Petrifies approaching hypnotized zombies, not normal plants; creates a stationary damageable slab. Slab HP fixed to 1100 rather than the original variable health calculation.
- Spikerock: directly plantable, 250 sun, 300 HP, 20 damage per 0.5 seconds, 5-second recharge. Ground faction is ignored by normal eat targeting; giant strikes take a third of max HP, pushed objects can crush it. Plant Food pulls eligible zombies in its lane and pulses contact damage for 4 seconds. Spear-mint summons the same new contact behaviour. Exact original damage/knockback timing and stage visuals remain subject to interactive testing.
- Three levels: Heavy Metal (18), Arcade Invasion (19), Stone Gaze (20). Previous level scene files are untouched.

## Resources and implementation

13 original PAM timelines decoded from the supplied RSB, 9 texture atlases, matching original sprite-region metadata. New reusable Lua components: heavy_zombie, pushable_obstacle, imp_landing, imp_landing_finish, spikerock.
The original property subset is preserved in PRE83_ORIGINAL_PROPERTIES.json; HP for the principal zombies and Spikerock base values follow these tables; movement speed, obstacle HP, some bite timings and bonuses are adapted to this runtime. No global balance change. Summoned Spikerock stats were aligned to the new card.

## Validation and limitations

Lua 5.4 syntax and 11 pure Lua regression suites checked with a mocked Engine API (including the new heavy zombie suite).
All TOML manifests parsed; animation labels, frame markers, atlas bounds and entity/level references checked.
No native Rust compilation, graphics execution or interactive level testing in the build environment.
Cabinets and slabs use physical targets but do not dynamically reserve cells in the placement grid. Special attacks and effects do not yet have all original immunities and timing rules. Airborne Imp uses a simplified descent, and some enemies can target it before landing. Pulling and other movement effects are implemented using existing waypoint APIs; interactions between them require integration testing.

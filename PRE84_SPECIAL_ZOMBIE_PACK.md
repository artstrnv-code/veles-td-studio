# pre84 — Special Zombie Pack (gameplay prototype)

Base: pre83.1 CORE API BUGFIX. Rust source and scenes 01–20 are unchanged.

## Content

- Disco-tron 3000: configurable formation, interval and summon limit; edge lanes produce three dancers instead of four.
- Disco Jetpack: airborne locomotion, friendly version can damage opposing zombies.
- Bug Zombie: airborne carrier, spawns a walking passenger when destroyed.
- ZCorp Consultant: requests a neighboring-lane waypoint for eligible allies; edge-aware and dispatch-local reservation.
- ZCorp HelpDesk: separate descending entity enters the board at a configured position; grounded entity throws its laptop at a forward target after damage, gains speed, or damages nearby allies if destroyed before throwing.
- Chicken Wrangler and Weasel Hoarder: one-shot swarm release on configurable health threshold, contact (chickens) or death. Friendly summons use matching hypnotized definitions.
- Zombie Chicken / Ice Weasel: fast melee attackers with low HP.
- Hypno-shroom (`hypnoshroom`): bite converts the attacker in place, changes direction and targeting and preserves identity and armor. Plant Food arms the bait; its next eligible eater becomes a friendly Gargantuar. A snapshot-local claim prevents duplicate conversion. This release interprets the requested 'гипнокапуста' as Hypno-shroom.

## Implementation

`components/special_zombie.lua`: reusable parameterized formation, payload, airborne, lane-shift and laptop behaviors. Spawned allies are distinct data definitions because the current queued spawn API does not return an object ID. `hypno_bait.lua` configures the bait and Plant Food interaction. Existing `melee_attack.lua` handles the bite conversion; `impact_receiver.lua` accepts lateral waypoint requests. `contact_damage.lua` excludes airborne targets. The existing mower behavior and native engine API were retained. A number of additional allied/internal definitions are registered through the normal Creator project loader.

Levels 21 (Disco Flight), 22 (Swarm Release), 23 (ZCorp Shift), 24 (Special Zombie Mix). All four offer Hypno-shroom in the inventory. Existing animation catalog entries are reused as explicitly temporary visual stand-ins; no original graphics for the new actors were present in the base archive. No RSB source or new PAM/atlas files were available. The Hypno-shroom card uses the existing Shadow-shroom card until the real resource is provided.

## Limitations

This is a mechanics-first prototype, not an exact reproduction. Values and timings are provisional. Formation is capped, aircraft movement and visual height are simplified, passenger is a newly spawned entity, parachute drop replaces the descending entity and does not transfer lost HP, laptop damage is applied directly instead of using an animated projectile, and lane shifting covers only actors with the impact receiver. Full airborne collision layers, original flight/landing and attack markers, all freeze/immobilization interactions, original immunity rules, and exact special zombie/Plant Food combinations remain to be validated. Hypno-shroom conversion currently covers standard melee_attack bites, not every custom heavy-zombie attack path. The existing heavy zombie and mint systems are otherwise preserved. No native compilation or interactive Creator Tool test was possible in the container.

## Verification

- Lua syntax: all project components checked with `texluac -p`.
- 12 existing/new mocked Lua suites executed via `texlua`, including `tools/check_special_zombie_pack.lua`.
- TOML parse and static cross-reference check: 137 definitions, 124 animation entries, 24 scene files; referenced PAMs, component scripts, inventory entities and wave spawn IDs exist.
- Full Rust tree and original 20 levels byte-identical to pre83.1. Full ZIP checked for CRC.
- These are syntax, data and mocked behavior tests, not an ECS integration or native build result. Run `cargo test` and the usual Creator build on the target PC.

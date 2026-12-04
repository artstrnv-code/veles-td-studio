# pre77 — Shadow Family

Six original plants: Moonflower, Nightshade, Shadow-shroom, Dusk Lobber, Grimrose, Shadow Peashooter. Original PAM/atlas assets and inventory icons. The source RSB's relevant plant/type/projectile properties are preserved in `projects/pvz_playtest/reference/shadow_rsb_properties.json`.

## Architecture
- `aura_member.lua`: opt-in family membership and source radius in Chebyshev grid distance. Records adjacent family members and source count separately; ordinary power is boolean, not multiplied by overlap. Source deletion updates the next snapshot. Original normal/powered sprite layers toggle on transition.
- `family_attack.lua`: data-selected behaviors, marker-triggered attacks with timer fallback, shared Plant Food charge reservation. New plants configure their mode through TOML.
- `shadow_projectile.lua`: swept direct hits or waypoint-based lob arcs with one landing impact.
- `contagion.lua`: opt-in poison transmission for enemies, without continuously refreshing an infected target.
- `armor_effect.lua`: visual companion for named armor, with damage stages.
- Preview draws cell aura coverage behind entities, with overlap deduplicated. The host API and simulation are unchanged.

## Play
Choose `level_10.toml` (Moonlight Garden, six shadow plants) or `level_11.toml` (Shadow Siege, mixed selection). Plant a Moonflower beside other family members; remove it to check power loss. Use Plant Food on each plant. Original costs, health and recharge are loaded as authored values in entity TOML. Other values are adapted where the simulation differs. The prior nine scenes are unchanged.

## Limits
The game is not a pixel-perfect recreation. Grimrose and powered Shadow Peashooter use lethal damage rather than a complete zombie sinking animation. Aura uses a rasterized original PAM tile, not a live animated overlay. Lob arcs use waypoint movement and captured landing points. Marker fallback, shield companion, and special effects need actual in-game testing; previous plants retain their earlier balance. No new metaprogression. Rust compilation and full graphical play were unavailable in this environment.

## Checks
`tools/check_shadow_family.lua` exercises aura overlap and removal, sun cap, shared charge reservation, leaf regeneration, poison, multi-row attack, piercing, Grimrose consumption and projectile lifetime with a deferred mock. All Lua files were parsed using Lua 5.4; previous Lua check scripts were run as well. This is not an integrated Rust test.

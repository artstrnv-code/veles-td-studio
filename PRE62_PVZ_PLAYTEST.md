# pre62 — First PvZ playtest project

Open `projects/pvz_playtest` in Creator, or launch directly:

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest
```

Open `scenes/level_01.toml` or `scenes/level_02.toml`, press Preview, choose all three cards, Start, then click a card and a free grid cell. The two authored levels have 6 and 10 enemies respectively. A live attacker reaching x=0 loses the level. Victory requires the timeline to be exhausted and all hostile actors (including death animations) removed. The existing Creator demo is untouched; level progression is manual.

## Content

- Peashooter: existing PAM and ranged attack component; 150 HP, 25 damage, cost 100.
- Sunflower: existing income component; cost 50, 100 HP, adds 25 sun every 150 ticks (5 seconds at 30 Hz). Temporary geometric rendering, no original sunflower art available. Sun is credited directly; no separate collectible object yet.
- Wall-nut: 600 HP, cost 50, cooldown 12 seconds, collider and death components. Temporary geometric rendering; no original art available.
- Browncoat: existing PAM, movement and melee; 75 HP.
- Conehead: alias of the Browncoat PAM with a reusable armor component, 125 armor durability on top of 75 body HP. Armor visibility is updated using the three existing authored cone layers. Armor math remains in Core. The Lua snapshot exposes read-only `engine.object_state[id].armor` (`key`, `current`, `max`).

The values are provisional gameplay parameters chosen for these two levels, not official PvZ2 stats. No changes to old projects, and no new dependencies. Existing PAM and atlases copied byte-for-byte; no external art added. The HUD also displays the number of scheduled spawns remaining (not the number of living opponents).

## Verification

`cargo test --no-default-features --test pvz_playtest`

The six Rust tests cover world conditions, both authored levels, economy, armor, defeat, and victory. See TEST_REPORT_PRE62.md for actual verification status.

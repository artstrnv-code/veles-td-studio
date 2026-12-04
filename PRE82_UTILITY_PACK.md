# pre82 — Utility & Manual Artillery Pack

Full source release based on pre81. The old 15 scene files are unchanged. All seven new cards use original PAM resources extracted from the provided RSB; 16 animation files are imported. Original properties are retained in `projects/pvz_playtest/reference/utility_rsb_properties.json`. Some values and special behavior are adaptations, not a bit-exact reproduction.

## Cards

- Intensive Carrot (100 sun): marks the last real death of a persistent planted entity in its cell, never shovel removal. The inventory checks the required cell state before charging. After the attack marker, the plant is spawned again, claims the cell and starts at 50% maximum health (100% with Enchant-mint, capped at maximum). Recreated plants are new instances, not restored per-instance buffs.
- Lemonaid (150 sun): heals a damaged ally in its row by 100, starting the action on a <=50% health target; produces sun. Plant Food heals that row, revives a recorded plant in a free cell and produces 100 sun. A configurable deterministic chance triggers free Plant Food on a supported healed plant. Enlighten-mint adds healing, free-food probability and a second revival. Healing is direct on the animation marker, with a separate original effect, rather than a fully simulated traveling healing bolt.
- Cran Jelly (75 sun): transforms, rolls from the first cell of its lane, damages overlapping enemies every tick; kills leave slowing damaging goo. Contain-mint strengthens damage and goo. Single lane at level one; no ordinary Plant Food ability for this consumable.
- Banana Launcher (500 sun): click the ready plant, then a target grid cell; Escape or selecting a card cancels aim. Manual rocket deals 1200 splash damage, reloads in 20 s. Plant Food launches four rockets at deterministic enemy-selected cells. Arma-mint: 3200 damage, 2 s recharge. Rockets have separate movement and landing effects. The rocket splash shape and targeting are approximated; reticle uses the generic drawn crosshair.
- Arma-mint: 6 s, four falling splash/stun projectiles. Contain-mint: 10 s, stuns enemies for 4 s. Enchant-mint: 11 s, converts two enemies, restores 50% of their maximum health, changes targeting and direction. Hypnotized actors keep their existing armor/identity. Existing family system handles overlap/expiration. All three cost zero and recharge in 85 s.

## Reusable engine primitives

`engine.adjust_health(id, delta)` queues a generic finite signed health adjustment, clamps to maximum and cannot revive a dead instance. Negative adjustments are health edits, not typed combat damage; zero health follows the existing death lifecycle. No combat algorithms, collision, animation controller or tick scheduling changed. A dead plant is revived as a new entity entirely through authored Lua.

`creator::input::aim_at` routes `aim` and `aim_target` interactions via a scene-local `pointer_aim` state and per-object `pointer_target` with x/y/row/column. No Banana-specific gameplay in Rust. The generic `inventory.requires_cell_state` checks a scene key prefix plus row/column before spending. Creator exposes the field. `visual_flip_x` is a generic object script-state mirror for presentation.

New reusable Lua factories: `revival_record`, `support_plant`, `manual_launcher`, `targeted_impact`, `cranberry`. Existing plant-food components accept an authored free-charge flag, and existing mints/melee handle additional modes.

## Test scenes

16 Second Chance (6 waves, 42 zombies, 8 slots): deliberately lose a plant, place Carrot at its former cell, compare with Lemonaid's healing, test jelly and Contain/Enchant.
17 Manual Artillery (7 waves, 52 zombies, 9 slots): select Banana and Arma-mint, target a crowded cell, test recharge and Plant Food. Both scenes start with 1200 sun.

## Verification and caveats

10 Lua 5.4 test suites (mocked API) passed, syntax of 68 Lua files, parsing of 156 TOML files, 2340 atlas regions, all 91 animation catalog entries and scene references checked. Native Rust integration tests in `tests/utility_pack.rs` are supplied but unexecuted: Cargo is not installed in the authoring environment. No native compilation or interactive gameplay validation. Balance/reticle/rocket flight and some visual transitions remain provisional. No leveling or metaprogression introduced.

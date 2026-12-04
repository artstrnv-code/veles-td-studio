# pre85 — Jurassic Marsh Pack & Hypno Bugfix

Base: pre84.1 Original PAM Integration. This is the first implementation of the Jurassic mechanics, with original extracted presentation assets. It is not an exact original-game recreation.

## New content

- Raptor: advances a nearby eligible zombie toward the house. Charmed: removes the enemy instead.
- Stegosaurus: advances a zombie and switches it to a valid adjacent lane. Charmed: removes it.
- Pterodactyl: selects a supported walker, suspends movement and biting, moves the carrier and passenger along an arc, then places the passenger behind the defenses facing right. If charmed during flight, the hostile passenger is removed instead. In this project the allowed walkers are browncoat, conehead and buckethead; Jurassic zombie variants are not added here.
- T. rex: periodically buffs eligible hostile walkers in its lane. Charmed: removes an eligible zombie.
- Ankylosaurus: advances a zombie and attempts to shift intersected single-cell plants to the left. Charmed: removes the enemy. Occupied, blocked or off-grid destinations are safe misses; no replacement plant is spawned.
- Perfume-shroom: 150 sun, 30-second provisional cooldown, single use, charms explicitly marked dinosaurs in its own lane, including an airborne carrier using its assigned lane. No Plant Food action. Original PAM-derived card icon and cloud effects.
- Levels 25–28: Raptor and Stegosaurus, Pterodactyl and T. rex, Ankylosaurus and Plant Shift, Jurassic Marsh Mix. Preset test inventory, including Perfume-shroom and Hypno-shroom. They use the existing modern lawn and normal zombie variants; they are not copies of the original Jurassic campaign.

## Architecture

`dinosaur_behavior.lua` is a reusable neutral actor behavior; modes, intervals, eligible positions, lifetime, animation states and transport definitions are data-driven in TOML. `lane_charm.lua` applies the one-use row-scoped charm. Dinosaurs have no hostile faction relation, no collider/placement footprint, and do not count toward the existing attacker-only victory or defeat rules. Their timers and persistent action state use the existing scene clock and script-state API.

Two generic engine APIs are introduced and documented in the Creator Lua reference:

- `engine.set_position(id, x, y)` / `GameApi::set_position`: root, non-grid object positioning, retaining identity and transform properties. A present combat lane is updated when a grid destination is in bounds.
- `engine.placement_shift(id, dc, dr)` / `PlacementCommand::Shift`: validated relative footprint relocation and matching transform adjustment. Preserves object ID, health, status and other runtime state. Conflicts are ordinary gameplay misses; legacy logical-only relocation semantics are unchanged.

Melee and impact-receiver behavior recognize carried walkers and the reversed movement direction after dropping. The transport state is persisted rather than kept only in a Lua closure.

## Hypno-shroom / invalid entity id

The observed failure could occur when multiple deferred commands reference an entity removed earlier in the same batch. `Game::apply` now checks handle dependencies again during execution and cancels work whose previously valid handles were removed. The original preflight still rejects IDs that were invalid at the start of the batch. Stale per-entity spawn/death/animation/interaction callbacks are filtered after despawn; global event history and `on_despawn` cleanup are retained. `hypno_bait.lua` additionally guards spawn and powered animation callbacks with live-object checks.

This addresses identified lifecycle races; the user's exact GUI reproduction has not been executed in this environment. Do not claim it is conclusively fixed on Windows until tested.

## Original resources

7 original PAM binaries, 7 decoded PAM JSON files, 6 original ETC1+A8 textures decoded to RGBA PNG, 270 new exact atlas regions. Selected source manifest stored in `reference/pre85_rsb_manifest.json`. Original labels for idle, charmed idle, attack, charmed attack, appearance, departure and charm activation are bound. Original source files remain in `source_pam`. The card uses a frame rendered from original art.

## Checks performed

- All 13 Lua 5.4 mock suites passed (12 existing, 1 new); all 53 component Lua files parse successfully. New tests emulate deferred state writes and cover all five dinosaur modes, charm isolation, plant shift commands, flight interruption, reverse direction, carried bite suppression and stale Hypno callbacks.
- `python tools/check_pre85_pack.py`: 7 PAM/profile bindings, original binary/JSON equality, region bounds, texture links, 144 entities, 28 level configurations.
- `python tools/check_pre84_1_graphics.py`: previous 17 profiles and 16 original PAMs still validate, including atlas bounds for all 3656 regions and 70 textures.
- Original first 24 level files and all 137 previous entity TOMLs compared byte-for-byte with pre84.1.
- New native regression file `tests/pre85_jurassic.rs` covers preflight vs in-batch stale handles, stale callbacks, grid relocation, four new scene loads, and Hypno-shroom planting/consumption with and without Plant Food. These tests have NOT been compiled or executed here: Rust toolchain is unavailable.
- Independent Pillow reference rendering of seven representative frames is provided separately; this is not a Creator screenshot.

## Known limitations / provisional decisions

- Native Rust compilation, GUI and exact level 23 reproduction are unverified. Run `cargo test --test pre85_jurassic` then `cargo build --features creator --bin veles-creator` in the project root. Launch using the existing Creator workflow.
- Kick, fling and push use position changes rather than physical throw trajectories; action effects and visual clips are timer-driven, not original marker-exact. Pterodactyl transport uses a simplified interpolated arc. Other plants may still target a transported zombie; bites and ordinary movement are suspended. Exact carrier anchoring, scales, sound and source-game timing need an interactive pass.
- Dinosaur target eligibility is limited to ground attackers with the existing impact-receiver opt-in. Stegosaurus selects an adjacent row; original multi-row variants are not fully reproduced. Charmed dinosaur kills share the removal implementation; the visual clips differ, but exact original kill physics are not recreated. Ankylosaurus tries independent leftward shifts in ordered cell order, not a fully atomic whole-chain push/crush mechanic.
- Lifetime, ability intervals, speed multiplier, cooldown and visual scale/origin are provisional values. No new Jurassic plants or zombie variants, world map or campaign changes.

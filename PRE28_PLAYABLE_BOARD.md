# pre28 — Playable board

Run `cargo run --features graphics --example original_pam_combat`. The default
scene is a playable level, not the old pre27 multi-lane fixture.

- P: plant a Peashooter in the highlighted cell under the cursor (100 sun).
- R: restart the current mode. L: return to a fresh playable level.
- B/C/M: previous normal duel, Conehead duel, and multi-lane test; S/Space/W/D
  remain debug controls only in those modes. Esc: exit.
- HUD: sun, plant cost, pending enemies, time, victory/defeat.

`content/board_level_demo.toml` specifies 5 rows, 9 columns, cell bounds,
PAM origin offset, entry position, income and all wave timings/lane/definition
entries. Rebuild after editing (the visual example embeds TOML via include_str!).
The prototype begins with 300 sun and credits 25 every 5 simulation seconds.
Three scripted waves start at 7, 22 and 40 seconds (last spawn at 45); 5
Browncoats and 2 Coneheads total. These are provisional playtest parameters.
There is no sunflower, falling/collectible sun, seed-card selection, planting
cooldown, lawnmower, pause menu or original lawn background in this release.

## API and architecture

`BoardGeometry` maps top-down coordinates to a cell and to a PAM-relative origin.
`BoardLevel::plant` checks level status, bounds, occupancy and affordability,
then attaches the animation and registers the plant with AnimatedBattle. Sun
is deducted only after successful creation; dead plants free their cells.
`BoardLevel::step` uses existing `LevelTimeline` (typed compile_source) to spawn
animated melee participants and advances the existing AnimatedBattle exactly
once. `advance` accumulates fixed-tick backlog; both waves and income are on
simulation time. Victory requires all scheduled enemies spawned and removed
(including completed death animation). Defeat occurs when a living enemy's
visible anchor crosses the board's left boundary. Terminal levels stop ticking.
`AnimationCatalog::alias` reuses the Browncoat PAM for the separate Conehead
object definition; armor is equipped by the existing appearance profile.

The simulation module is independent of Bevy Graphics and has a Rust API;
board placement/wave controls are not yet bound to Lua. Existing combat,
projectile, armor, hit feedback and PAM rendering mechanisms are reused.

## Verification

`cargo test --test board_level`, `cargo test --test multi_lane_combat`,
`cargo test`. The eight board regression tests cover grid edges, valid and
rejected placement, income/backlog, exact wave time and armor, freeing cells,
terminal defeat, terminal victory after animation, and actual projectile hits.
Cargo and graphical execution are pending local verification.

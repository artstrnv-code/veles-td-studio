# pre63–pre64 — Collectibles, one-shot lane defenses, shovel

## Installation
This incremental patch overlays the unmodified pre62 source project. Extract into the directory containing Cargo.toml, accepting replacement of the listed files. Back up any locally edited project TOML/Lua before replacing them. No files need deleting.

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest
```
Open either level in Creator and launch Preview. Choose the three cards and Start.

- Sunflower creates a `sun` entity every 150 ticks (5 seconds at the demo's 30 Hz). Click the yellow temporary sprite for 25 sun; if ignored, it disappears after 300 ticks (10 seconds). No passive credit from Sunflower remains. Sun entities are not inventory cards or placed grid occupants. Click targets take precedence over placement and are rendered above other entities. Collection is disabled while paused or finished.
- Each lane has one neutral `lawnmower`. It waits near the left edge, starts moving right when an attacker reaches its trigger radius, applies untyped damage to attackers in that lane and is removed at the configured end coordinate. It is not a grid occupant. The stock configuration uses one mover per lane, x=18 at spawn (the legacy default direction moves it left by 6 units on the first 30 Hz tick before on_spawn stops it), speed 180, trigger 36, damage 1,000,000, lane half-width 24, end x=600. These are sample content values, not universal Core rules. Move endpoints/initial positions when changing the layout. The normal defeat rule still applies after a mower is consumed.
- Shovel is optional (`[inventory] shovel = true`, also in Scene settings). Select Shovel, then click an occupied cell in the configured inventory layer. Removes the object without refund or resetting card cooldown. Click an empty cell to do nothing. Escape clears the selected card/tool. Clickable entities are handled before shovel or placement. No removal of unplaced scene objects.

## Reusable interfaces
- Rust `GameApi::spawn(definition, x, y)` / Lua `engine.spawn(definition, x, y)` enqueue the creation of a registered definition. The public ID is assigned when the command is applied; it is available via ordinary spawn events. Coordinates and definition are validated during preflight.
- `on_interaction(ctx)` is a component callback for target-side interaction outcomes in strict and resilient dispatch; fields include `source`, `target`, `key`, `accepted`, `outcome`, `id`, `tick`, and `dt`.
- `creator::input::click_at(game, lua, x, y, radius)` picks the nearest active enabled `click` interaction, using the target itself as the source for the pointer event. It dispatches the queued event without advancing game time. No reward logic in this function.
- Detached `engine.object_state` exposes faction and health as well as existing fields. The reusable Lua sweeper uses faction/distance checks and ordinary damage commands, not PvZ-specific Rust code.
- `Inventory::shovel(game, cell)` uses existing logical placement and despawn. Optional `shovel` configuration defaults to false for older scenes.

## Content and limitations
The `creator_demo`, original `pvz_demo`, original PAM files and atlases are unchanged. New sun and mower sprites are simple non-original geometric placeholder PNGs; original Sunflower, sun, lawnmower and Wall-nut artwork is unavailable. No sky-generated sun, animation for collecting/falling sun, or shovel sound is included. The mower uses a discrete radius check and is tuned to the sample lane geometry. No dependencies or checkpoint schema changed. This patch does not contain local user edits to pre62.

## Verification
Lua 5.4 syntax and TOML syntax checked; three new component behaviors exercised using a mocked Engine API. Five new Rust integration tests and updated pre62 tests are included. Cargo/rustc not available in the environment, so Rust tests and the graphical host still require local validation.

```powershell
cargo test --no-default-features --test creator_playtest_tools
cargo test --no-default-features --test pvz_playtest
cargo check --no-default-features --features creator --bin veles-creator
```

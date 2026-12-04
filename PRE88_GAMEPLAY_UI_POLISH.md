# pre88 — Gameplay & UI Polish

Base: working pre87 Campaign Core. No new plants, zombies or levels. Existing campaign IDs and save format retained.

## Aiming
The creator input API now exposes `PointerTargetMode::{Grid, World}`, `resolve_pointer_target`, `active_pointer_target` and `aim_at_with_bounds`. Grid is the backward-compatible default. World mode preserves floating-point coordinates, including points outside planting cells but within the playable background. The GUI uses the same resolution function for the reticle and the click. The reticle is drawn above entities. The Lua `manual_launcher` component declares its mode; Banana Launcher uses `target_mode = "world"`. Rockets retain the existing flight and splash rules. Escape cancels held tools/aim first in the campaign host.

## Camera and dinosaurs
`[visual.camera]` supports `zoom` (default 1.0) and world `offset` (default [0,0]); the scene form exposes both. All 30 playtest levels use 1.2 zoom. A single letterboxed viewport is used for world rendering, clipping and inverse pointer coordinates. Grid dimensions and combat ranges are unchanged. The original stegosaurus PAM explicitly has separate head and tail clips; the stationary T. rex and other edge actors use intentionally partial silhouettes. Camera cropping conceals their exposed cut edges rather than inventing geometry absent from the source. The perched pterodactyl spawn X is 625 in levels 26, 28, 30 to align the partial resting art with the right edge; it returns there after carrying. Its flight logic is unchanged. Original PAM files and atlases are byte-identical to pre87. Full head/tail choreography and exact source-game dinosaur placement remain future work.

## Campaign presentation
Original island illustrations replace previous generic/partial crops. Seven original UI resource regions extracted from the supplied RSB: three world illustrations, green button normal/pressed, back button normal/pressed. Source region records in `reference/pre88_menu_manifest.json`. Campaign asset paths remain configurable; new fields optional. Buttons preserve side edges when stretched, world cards show island silhouettes and progress, level cards are compact with status and Play/Replay, and short lists center themselves. Long lists have a painted scroll rail, arrows, wheel, drag and keyboard controls. No new campaign-specific code in the reusable list model. World display names were renamed Backyard Trials, Special Encounters and Jurassic Trials; they remain test worlds, not original complete maps. No save migration required.

## Validation
- 15/15 Lua 5.4 mock test suites passed, including fractional off-grid target and legacy grid-mode check. 53/53 component syntax checks passed.
- Previous pre84.1/pre85/pre86 graphics validators passed: 3,889 atlas regions, 76 texture files, all project TOML parsed; dinosaur and primal original PAM/profile checks passed.
- Compared scene and entity TOML data against pre87: all 30 scene gameplay configurations identical except authored pterodactyl home X; all 155 entity configurations identical except Banana target mode. All PAMs, profiles and atlases unchanged. No old files removed.
- Independent Pillow rendering compares old/new camera on original frames from level 28; not a screenshot of the Rust application.
- Added `tests/pre88_polish.rs` for native camera parsing/roundtrip, target geometry, off-grid rocket and list centering. Rust compiler and GUI are unavailable in this environment; these tests have not been built or run. Native build and interactive playtest still required.

Run from project root:

```powershell
cargo test --no-default-features --test pre88_polish
cargo run --no-default-features --features creator --bin veles-creator -- --campaign projects/pvz_playtest
```

Test Banana on level 17 (including a point between cells and sidewalk), dinosaurs on 25–28 and 30, and all three campaign world cards. Resize window and verify the reticle stays on the cursor. Camera cropping is not a full dinosaur animation rewrite. Artistic world maps/ScrollCanvas and plant selection UI redesign are outside this release.

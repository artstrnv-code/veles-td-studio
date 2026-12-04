# pre87 — Campaign Core & Main Menu

## Launch on Windows

From the project root:

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- --campaign projects/pvz_playtest
```

Alternatively launch Creator as before, open `projects/pvz_playtest`, and click **Play campaign**. Normal Preview still works independently and never changes campaign progress. The game window uses the same Preview runtime and field controls, not a second combat simulation.

## Changes

- `src/campaign.rs`: portable campaign definitions, prerequisite validation, progress, screen state and Back navigation. No graphics dependency. Level IDs are globally unique; prerequisites may reference only previous levels. Progress is recorded on victory only. Scene paths are restricted to the project; art paths are validated by the existing asset API.
- `src/ui_list.rs`: reusable scroll geometry and selection state. `src/bin/creator/scroll_list.rs`: horizontal/vertical egui adapter, clipped custom item painting, wheel, drag, arrows, slider, keyboard selection and activation. Current menus use the horizontal orientation. General interactive child widget composition is not implemented yet; custom items are painted through callbacks.
- `src/bin/creator/campaign_host.rs`: main menu, settings, world list, level list and game host. Returning restores the previous list offset. Settings control smoothing and debug labels for newly opened levels in the current session.
- `projects/pvz_playtest/campaign.toml`: three explicitly named test worlds: mechanics (1–20), special zombies (21–24), Jurassic (25–30). All test levels are intentionally unlocked. Add `requires = ["level_01"]` to a later level or world for sequential progression. The original worlds and their authored maps are not supplied here.
- Six original cropped textures from RSB: `IMAGE_MAINMENU_BACKGROUND`, `IMAGE_UI_MAINMENU_PVZ2_LOGO_HORIZONTAL`, `IMAGE_UI_MAINMENU_BTN_BKGD`, `IMAGE_WORLDMAP_MODERN_ISLAND21`, `IMAGE_WORLDMAP_EIGHTIES_ISLAND43`, `IMAGE_WORLDMAP_DINO_ISLAND16`. Extracted at 768 resolution from the supplied seven chunks using the existing RSB/RTON/ETC1-A8 tools. Layout is new; the original UI scripts and map layout are not recreated.
- Campaign progress stored as `campaign-progress-playtest.json` inside the project. Saves use a synced temporary file and rename. Do not launch multiple campaign writers simultaneously; concurrent saves are not merged. Invalid save files are reported, not reset automatically.

## CLI

```powershell
cargo run --no-default-features -- --campaign projects/pvz_playtest
cargo run --no-default-features -- --campaign projects/pvz_playtest --play level_01 --ticks 900
cargo test --no-default-features --test pre87_campaign
cargo check --no-default-features --features creator --bin veles-creator
```

The CLI simulation does not automate planting or choose cards. It advances the selected scene with no player input and records a victory only if the scene actually reaches Victory.

## Verification

Executed: all 14 existing Lua mock tests using installed Lua 5.4 shared library; campaign TOML parsing; 30 unique level IDs and exact scene name/path checks; all six cropped PNGs decoded and verified; byte comparison of every pre86 project gameplay asset and configuration; no existing project content changed. Rust regression tests are provided but not executed: no Rust toolchain is installed in the build environment. GUI, actual progress writing, Windows and native compilation remain unverified.

## Manual acceptance

1. Build and launch campaign. Open Settings, toggle smoothing/debug labels, return.
2. Scroll world and level lists by mouse wheel, drag, arrows and slider; test that dragging does not open a level.
3. Open levels 1, 23 and 30, return using Back to levels. Verify previous scroll position. Win a level and verify Completed, restart application and verify persistence. Defeat must not mark completion.
4. Verify ordinary Creator Preview still opens scenes without changing campaign progress.
5. Run the CLI and Rust tests above.

Known pre86 dinosaur rendering issue remains deferred as requested. The free-position artistic level maps, campaign visual editor, persistent settings, full original-world content, and exact original UI are later milestones.

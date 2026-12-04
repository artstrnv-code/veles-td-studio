# pre89 — ScrollCanvas, World Maps & Ankylosaurus displacement

Base: pre88 Gameplay & UI Polish. Existing worlds, level IDs, progression,
scene files, plant inventory, targeting and gameplay camera remain unchanged.

## Reusable UI primitive

- `src/ui_canvas.rs`: project-neutral `CanvasView`, `CanvasItem`, `ScrollCanvas`,
  `hit_test`. No eframe or PvZ dependency. Content coordinates are independent
  of viewport pixels. The model handles pan bounds, centering, inverse pointer
  transforms, drag, smooth scroll, item selection and reveal.
- `src/bin/creator/scroll_canvas.rs`: eframe adapter. A client provides its own
  painting closure and enabled-item predicate. Input is shared: wheel, mouse
  drag, arrows, Enter and horizontal scrollbar. The viewport clips content;
  the camera is retained separately for each world while playing a level.
  Explicit scale is supported for general 2D content; campaign uses fit-height.
- `CampaignHost` keeps the pre88 world selector, replacing the level list only
  when a world defines a map. Old campaigns without a map keep the ScrollList.

## Authoring

`projects/pvz_playtest/campaign.toml` defines optional map geometry, decoration
images and positions. It has three maps, 30 level points and 51 decoration
instances (including level platforms). The path connects level points in their
listed order. All 24 additional art files are exact crops from the supplied
RSB: Modern, Eighties and Dino world map atlases. Source group/atlas/rect records
are in `reference/pre89_map_manifest.json`; extraction is reproducible via
`tools/extract_pre89_map.py`. These are custom test layouts, not exact copies of
original PvZ 2 campaign geography. No new unlock requirements were imposed.

Example fields (world and level tables keep their existing IDs):

```toml
[worlds.map]
size = [1200.0, 560.0]

[[worlds.map.decorations]]
image = "assets/textures/campaign/map_modern_1.png"
center = [130.0, 270.0]
size = [172.0, 105.0]

[[worlds.levels]]
id = "level_01"
name = "First defense"
scene = "scenes/level_01.toml"
map_position = [130.0, 250.0]
```

Map coordinates, dimensions, asset paths and required level positions are
validated by Campaign. No change to progress JSON format. The visual campaign
editor is not part of pre89.

## Ankylosaurus

Previously `dinosaur_behavior.lua` sent a single position update to the final
coordinate. The push mode now initializes a receiver-owned `impact_active`
slide. `impact_receiver.lua` advances it at fixed ticks with ease-out progress,
sets an exact final position and restores normal movement. Walking is paused by
an existing speed effect; the existing melee guard suppresses bites during
active impacts. The push no longer depends on the continued existence of the
source dinosaur. Other incoming impacts are deferred while the slide is active.

`push_seconds = 0.65` is a provisional, configurable duration. The displacement
length and plant shift behavior are unchanged. This is a ground slide, not an
original frame-authored knockback animation; the timing against the original
attack clip and in-game feel still need validation. Other dinosaur modes retain
their existing movement. Plant movement is still cell-atomic.

## Verification

- All 15 existing Lua 5.4 mock suites passed, including a strengthened Jurassic
  test checking initial, intermediate and final positions, movement restoration
  and plant shifts.
- Static checks: all map positions and image references, TOML syntax, all 30
  previous scene files and other unchanged entity definitions, archive CRC.
- Added native tests `tests/pre89_canvas.rs` for coordinate transforms, viewport
  bounds, click stacking, smooth reveal, map validation and real-runtime Anky
  slide. These tests and the Rust/eframe build were **not run**: this environment
  does not have a Rust toolchain. GUI behavior remains unverified.

## Run

```powershell
cargo run --release --no-default-features --features creator --bin veles-creator -- --campaign projects/pvz_playtest
cargo test --no-default-features --test pre89_canvas
```

Choose each world, drag the level map, use the wheel, click a level, and return
with Escape. Check level 27 (Ankylosaurus and Plant Shift) and level 28.

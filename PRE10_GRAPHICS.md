# PvZ2 Engine 0.1.0-pre10 — Bevy graphics preview

## What changed

- Introduced an **optional Bevy 0.20 graphics dependency** behind `graphics` feature. Existing `bevy_ecs` 0.20 code and the headless default are retained.
- Added `visual.rs`, a renderer-neutral atlas manifest parser / exact PAM resource ID resolver and a safe layer-by-layer interpolator. TOML data is validated on load, including duplicate keys, unsafe texture paths, and invalid pixel rectangles.
- Added `examples/visual_demo.rs`: real Bevy 2D window, orthographic camera, five-lane debug lawn, `Game::advance_seconds` bridge from render time into fixed 30 TPS, source PAM animation of Peashooter, a moving zombie placeholder bound to the actual ECS `WorldPosition`, and persistent Bevy Sprite entities for PAM parts.
- Added `content/atlas_manifest.toml`. Currently **empty by design**: original atlas image UVs have not been verified. The renderer displays colored debug layer markers until correct coordinates are entered.
- Added separate headless smoke example and visual data tests so the data pipeline can be exercised without downloading the renderer.

## Run (Windows PowerShell)

From the project root `pvz2_engine`:

```powershell
cargo test
cargo run --example visual_data_check
cargo run --features graphics --example visual_demo
```

The third command builds **full Bevy 0.20** and will download substantially more crates and compile longer than previous releases. Once running, press **ESC** to close the window. This is a diagnostic graphics preview, **not** a complete game or a passing test indicator.

Ordinary `cargo run` remains the familiar diagnostic headless mode and still reports `TEST SUCCESS`/`TEST FAILED`.

## Atlas manifest and files

PAM JSON `image[].name` contains a full resource ID such as `peashooter_38x24|IMAGE_PLANT_PEASHOOTER_PEASHOOTER_38X24`. A real atlas manifest must map each resource ID to a known PNG and **verified rectangle in pixels**:

```toml
[[region]]
id = "peashooter_38x24|IMAGE_PLANT_PEASHOOTER_PEASHOOTER_38X24"
texture = "atlases/PlantPeashooter_768_00.png"
rect = [10, 20, 38, 24]  # illustrative only — NOT actual coordinates
```

Texture files must be placed under `assets/`, e.g. `assets/atlases/PlantPeashooter_768_00.png`; `texture` is relative to that folder. The manifest itself is loaded on program startup from `content/atlas_manifest.toml` and does not require recompilation after edits.

**Do not treat the example coordinates as recovered metadata.** The partial PTX/PNG extractions available in the project do not supply reliable per-resource rectangles. This remains a dedicated resource-extraction task.

## Architecture

`PAM JSON -> prepared AnimationAsset -> ECS AnimationComponent -> AnimationDrawList -> visual.rs resolver -> Bevy Sprite`.

- One fixed-tick simulation updates game entities and player animations. Rendering reads snapshots and interpolates equal layers between snapshots for smoother display.
- Renderer data is isolated from `core.rs` and Lua. Only a client-facing example requires GPU/windowing.
- Atlas textures are loaded/cached through Bevy `AssetServer`, rather than decoded each frame; Sprite entities persist between frames.
- Actual `use_action` frame events are printed by the preview. **They do not yet automatically drive combat**.
- `Sprite` transforms handle translation, rotation and scale. PAM shear/full 2D affine, additive blending, complex masks and perfect child animation timing still require a dedicated mesh/material backend.
- This initial renderer loops through visible parts and updates their Sprite components. It is suitable for functional previews, **not yet a batched production renderer**.
- The Browncoat is a colored rectangle because a corresponding BAM/PAM sprite setup is not yet integrated.

## Verification status

`cargo fmt` / TOML syntax / ZIP structural checks can be performed offline. Full Bevy 0.20 compilation or GPU execution must be done in an environment with crates.io dependencies. Record Windows compiler diagnostics before treating the graphics example as stable.

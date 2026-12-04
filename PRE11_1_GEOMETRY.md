# pre11.1 — PAM geometry and costume-layer analysis

## Confirmed from the provided Peashooter PAM

- `image[]` contains 37 logical image definitions and their original sizes.
- Eight nested sprite timelines named `custom_valentines`, `custom_01` through `custom_04`, `custom_halloween`, `custom_holiday` and `custom_thingsandstuff` reference image indices 6–13.
- A shared `_custom` container includes all eight outfit variants. The preview previously drew all of them together, creating stacked overlays (including a purple hood). The actual game must select which are visible; the general costume-selection engine is **not yet implemented**.
- High-resolution atlas crop rectangles are roughly 1.2× PAM logical sprite sizes. The pre11 preview incorrectly rendered crop pixel dimensions as world dimensions.
- Bevy sprites are centred, but the PAM image matrix applies to the image coordinate origin. The pre11 implementation did not adjust this pivot, causing misregistration even when the image ID was matched correctly.

## Changes

- Manifest `logical_size = [pam_width, pam_height]` for all 37 images; the original `rect` remains pixel-exact.
- The renderer uses the PAM logical size when creating the Bevy `Sprite`, and adds `A * (width/2, height/2)` to the composed affine translation, accounting for rotation and shear in the pivot calculation.
- The preview excludes images identified through the named `custom_*` child timelines unless explicitly toggled.
- **C** toggles all costume options (diagnostic only; not correct gameplay). **G** toggles the old and new geometric treatment. **T** switches between texture and debug markers. **Esc** quits.
- New automated tests verify source logical dimensions, optional costume IDs, affine pivot geometry, and malformed dimensions.

## Outstanding limitations

1. The 37 atlas-to-PAM image mappings were inferred heuristically in pre11, not obtained from authoritative packer metadata. Some parts may still be mixed up.
2. The atlas was alpha-trimmed. Exact original source-image transparent margins and offsets remain uncertain.
3. General 2×2 PAM shear is still approximated by Bevy translation/rotation/scale decomposition. Exact affine rendering needs a custom quad/mesh or shader.
4. Costume visibility is preview-only; production must implement named visual variants and a general appearance API.
5. Bevy/Cargo integration was not compiled here. Validate on Windows with the commands below.

```powershell
cargo test
cargo run --example visual_data_check
cargo run --features graphics --example visual_demo
```

Do not claim that the rendering is pixel-perfect or that the guessed atlas IDs are verified.

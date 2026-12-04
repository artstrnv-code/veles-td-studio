# pre11 — experimental Peashooter atlas reconstruction

## Actual source material inspected

- `content/animations/peashooter.pam.json`: **37** images (the original full PAM resource names and logical sizes).
- `assets/atlases/PlantPeashooter_768_00.png`: **256×256**, alpha mask yields exactly **37** connected components.
- `assets/atlases/PlantPeashooter_1536_00.png`: **512×512**, also exactly **37** components. Both images came from the previously extracted user-provided game cache.
- The atlas images are repacked differently between resolutions. Doubling the *positions* does not map one sheet to the other.

## Implemented

1. A reproducible offline inspection script `tools/analyze_atlas.py` (optional research dependencies: Pillow, numpy, opencv-python, scipy) finds alpha-component rectangles in each atlas.
2. The script computes a one-to-one PAM image-to-component **candidate** assignment from logical dimensions and an inferred scale (approximately **0.607** at 768). The 1536 regions are paired to 768 by comparing alpha/color shape, not sprite position.
3. All 37 candidate regions are exported in `content/atlas_manifest.toml`, with their actual measured alpha-tight coordinates in the 1536 atlas.
4. `content/atlas_debug/peashooter_atlas_numbered.png` labels the measured sprites by assigned PAM image index; `peashooter_region_candidates.csv` contains per-item dimensions, assignment residuals, and a `review_required` field.
5. `examples/visual_demo.rs` loads this atlas by default. Press **T** to switch between textured preview and debug markers; **Esc** exits. It reports unresolved PAM IDs once.
6. `examples/visual_data_check.rs` checks coverage of all PAM image IDs. Two new Cargo integration tests check ID coverage, PNG geometry and nonoverlapping rectangles.

## Fundamental limits — do not mistake heuristics for original metadata

- **The rectangles are measured from original PNG pixels, but the association of each rectangle to its PAM ID is inferred, not confirmed from the original game's resource metadata.** Particularly similar-sized small sprites may be swapped.
- Atlas boxes are **alpha-tight**, which may omit transparent padding present in original source images. Consequently, offsets/anchors may be incorrect and the composite animation may jitter or be misaligned. This release deliberately does not claim pixel-perfect PAM playback.
- The Bevy renderer continues to approximate arbitrary affine transforms (including shears). The renderer has not been built in the assistant's environment; Windows `cargo test` and `cargo run --features graphics --example visual_demo` are necessary.
- This release restores only Peashooter's experimental atlas. Other characters and atlas pages are not mapped.
- The debug screenshot is for manual review, not proof of original packing order. Correction via authoritative metadata or the editor is still required before marking mappings verified.

## Test on Windows

```powershell
cargo test
cargo run --example visual_data_check
cargo run --features graphics --example visual_demo
```

Inside the graphics window press **T** to compare the actual candidate textures to the previous colored PAM markers. If images are misaligned, this is an expected limitation of the guessed image associations and missing source-transparent margins, not necessarily a core rendering failure.

## Archive layout

Top-level project folder always `pvz2_engine` so that a newer source release can be extracted over the existing directory. Stale files are not automatically removed by ZIP extraction.

# 0.1.0-pre13 — OBB Importer + Visual Preview Corrections

## Added

- `src/obb.rs`: a container-level importer for user-supplied Android `.obb` files.
- `Game::fire_projectile_from(...)`: explicit world-space projectile spawn point for animation-driven muzzle anchors.
- CLI support:
  - `cargo run -- --scan-obb path/to/main.obb`
  - `cargo run -- --import-obb path/to/main.obb [output_dir]`
- Import manifest output at `obb_import_manifest.json` for reproducible local caches.

## Importer behaviour

The importer treats `.obb` as a ZIP container and extracts a curated set of resource-like files
by default (`.rsb`, `.pam`, `.ptx`, `.png`, `.json`, `.rton`, audio banks, text/XML/CSV).
Files are written into `output_dir/raw/...` with path sanitisation that rejects parent traversal.

This solves the packaging problem: the engine archive does **not** need to ship original PvZ2 data.
Instead, the end user imports their own OBB locally.

## Visual fixes

- `visual_demo` now hides both `custom_*` and `gatlingpea_*` variant layers by default.
  This is meant to reduce false overlays such as an incorrect eye/leaf substitution in the base preview.
- Manual `S` fire now spawns the projectile from a PAM-derived mouth/spit anchor when possible,
  instead of always using the plant's root position. This should move the pea closer to the actual muzzle.

## Known limitations

- This is an **OBB container importer**, not yet a complete RSB/PTX decoder pipeline.
  Extracted raw resources still need higher-level decoding/import stages.
- PAM-to-atlas identity remains partly inferred from extracted PNGs. Some small facial features may still need
  additional validation against original metadata.
- Full Cargo build and runtime validation must be performed on the user's machine.

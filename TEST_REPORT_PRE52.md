# Static verification — pre52

- All 78 PAM image IDs resolve in the atlas manifest; all 78 rectangles fit inside their two decoded PNGs.
- Both PAM JSON files and both PNGs are byte-identical to legacy project assets.
- All catalog clip labels and hidden sprite names exist. All creator_demo TOML files parse in Python.
- All legacy pvz_demo files unchanged; Creator demo scenes and Lua components unchanged. Entity changes limited to the `[visual]` metadata on Shooter and Walker.
- SHA-256 compared against pre50: 224 unchanged, 15 modified, 11 newly added files (including this report), none removed.
- Five new Rust regression tests in `tests/creator_presentation.rs` are authored but not executed.
- Cargo and rustc unavailable in the current environment. No build, automated Rust test result, or GUI run is claimed. The graphical result, additive-blend limitation, and visual scale/anchor settings need Windows verification.

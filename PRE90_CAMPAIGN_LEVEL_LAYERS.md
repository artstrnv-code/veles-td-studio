# pre90 — Campaign Editor, Level Editor & Render Layers

## Workflows
- Creator toolbar → Campaign editor: edit worlds, scenes, prerequisites, map dimensions, level positions and decorations. Use ScrollCanvas to navigate and position objects. Apply campaign draft, then Save the TOML tab. Existing progress is validated before applying.
- Scene settings → Start layout: choose entity, click field to place; plants snap to grid and occupy a placement layer, zombies use free coordinates. Right click selects; Move selected and Remove edit the selection. Apply then Save. Initial PAM poses are static; unavailable artwork uses icon/marker fallback. Preview runs the actual simulation.
- Waves: edit wave time and spawn groups, lane/coordinates, count, interval and relative delay_seconds. Up/Down changes list order; Sequence by list order recalculates arrival delays using the selected gap. Explicit delays determine chronological arrivals.
- Render layers toolbar edits project.toml priorities and sort_y; Entity settings chooses render_layer and z_index. Lower priority draws first, then optional Y, z_index, stable entity ID. PAM internal part ordering remains intact. Applies to Creator/game preview rendering; not a change to collision or grid occupancy.

## Compatibility
Optional placement_layer on initial scene objects registers occupancy without charging resources. Legacy free spawns remain unchanged. Optional delay_seconds defaults to zero. Old scenes are not migrated. The two Spikerock definitions use ground_objects. No new combat content.

## Verification
16 Lua mock suites and 53 component syntax checks passed. Native regression tests in tests/pre90_editors.rs are supplied but not executed: Rust toolchain unavailable. GUI interaction and native compilation remain unverified. Run:

```powershell
cargo check --no-default-features --features creator --bin veles-creator
cargo test --no-default-features --test pre90_editors
cargo run --release --no-default-features --features creator --bin veles-creator
```

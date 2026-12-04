# PvZ2 Engine 0.1.0-pre4 — Animation Core

## Scope and implementation

- Pure Rust, renderer-independent `animation.rs`: baked immutable frame snapshots, stable layer order, 2D affine transforms, nested sprites, frame events, labeled clips, looping and frame stepping.
- `pam_import.rs`: imports actual decoded PvZ2 PAM v6 JSON into runtime structures (using `serde_json`). Handles 2-, 3- and 6-element PAM transforms, frame append/remove/change commands, color, nested sprite refs, labels and `use_action` / `PlaySample` event strings.
- `animation_ecs.rs`: `AnimationComponent`, `AnimationDrawList` and fixed-tick ECS adapter. GPU integration intentionally not included.
- `Game::attach_animation`, `Game::play_animation`, `Game::draw_sprites`, `Game::drain_animation_events` connect ECS entities to prepared assets.
- `GameApi::play_animation` and `engine.play_animation(id, label, looping)` share one command for Rust/Lua callers.
- A decoded original Peashooter PAM is bundled as sample data; `examples/pam_peashooter.rs` demonstrates its import and frame traversal.

## Data flow

`original PAM -> previously decoded JSON -> import_pam_json -> immutable AnimationAsset -> Arc<AnimationAsset> -> AnimationComponent (per entity) -> DrawSprite list + AnimationDomainEvent`

The original file is read and decoded only during preparation. Neither ECS simulation nor animation stepping reparses JSON.

## Known limitations

1. The prepared draw list is **not yet rendered**. The missing atlas manifest / sprite UV mapping and Bevy renderer must be implemented in a later version.
2. Nested sprites are traversed via layer transforms; the first-pass nested playback does not reproduce every PAM timing and playback-control nuance. Recursive nesting is bounded to 32; hidden/masked layers, interpolation, and some per-frame metadata are not implemented.
3. The decoded PAM JSON is imported, but not converted back to binary PAM.
4. Named clips are derived from labels and the next label; complex original animation work-area conventions may require explicit segment data.
5. Runtime snapshot baking currently expands each frame's layer state. An eventual optimized/binary format can compress redundant frames once the playback semantics have been verified visually.
6. The current visual event `use_action` is only emitted to a queue; no automatic combat action is triggered. No frame-local Lua callbacks are executed.
7. The project-wide Cargo build and Bevy/Lua integration could not be compiled without registry dependencies (`bevy_ecs` missing). Only `animation.rs` was compiled separately with rustc and its four unit tests passed.

## Verify

Self-contained core tests:

```sh
rustc --edition 2024 --test src/animation.rs -o animation_tests
./animation_tests
```

With full Cargo dependencies installed:

```sh
cargo test
cargo run --example pam_peashooter
```

Next: atlas-resource-ID lookup, source rectangles, render batching, correct animation hierarchies and independent interpolation. Then visual comparison with original extracted assets.

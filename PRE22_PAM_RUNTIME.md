# pre22 — Generic PAM Animation Catalog

The same data-driven animation system is used for plants and zombies. No class or
asset-specific code is required to attach animations.

## Input

Decoded PvZ2 PAM v6 JSON is supported (`pam_import::import_pam_json`). Binary PAM
is **not** decoded by this release. The sample Peashooter PAM JSON is included.
There is no bundled Browncoat PAM yet; do not claim the zombie is visually animated.

Add an `[[animation]]` entry to `content/animations/animation_catalog.toml`:

```toml
[[animation]]
definition = "base:some_zombie"
pam = "content/animations/some_zombie.pam.json"
initial_clip = "idle"
looping = true
```

`AnimationCatalog::load(project_root, manifest)` validates files and imports once.
`AnimationCatalog::spawn(game, definition_id, position)` attaches a shared asset
and starts its initial clip. `attach` also works on pre-existing objects.
`Game::play_animation(id, clip, looped)` changes clips; `play_animation_all`
handles PAM assets with no labels. Each actor has its own `AnimationPlayer`, so
shared assets never share playback state.

## Playback fixes

- Explicit stored clip start prevents loops from jumping to the wrong label.
- Nested sprite additive compositing inherits from parent layers.
- Existing frame-crossing event emission, layered transformations, and Bevy bridge remain.

## Out of scope

- Native binary PAM decoding, atlas identity mapping, appearance/costume selection.
- Automatic event-driven clip changes (`walk`, `attack`, `death`) are a later gameplay
  layer; the animation system must not invent transitions for actors.
- One bundled PAM is not evidence all plants/zombies are visually ready.

## Checks

`cargo test --test pam_catalog`
`cargo run --example pam_catalog_demo`
`cargo test`

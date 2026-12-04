# VelesTDstudio pre24.1 — PAM appearance profiles and animation review

## Root cause of the screenshot

The authentic PvZ2 PAM contains *all* optional costume and equipment sprites in
its authoring timeline. These are **not** supposed to be rendered simultaneously:

- Peashooter: `_custom` contains all seasonal costumes; `gatlingpea_*` sprites
  are optional attachments.
- ZombieTutorial: `zombie_armor_*`, `butter`, `ink` and ground indicators
  are alternate equipment/status overlays, not the normal Browncoat look.

The old renderer drew all nested sprites indiscriminately. These layers covered
normal Peashooter parts and the zombie skull. They were **not** incorrectly
cropped from the RSB atlas.

**Second independent bug:** the binary decoder divided *frame-change* affine
matrix entries by `1310720` instead of `65536` (16.16 fixed point). Some
individual body parts shrank to 1/20 of their intended size when the timeline
advanced. The **image-initial** transform uses a separate scale and is not
changed. Both PAM JSON assets were regenerated from the bundled binary PAMs.

## Fix

- `AnimationPlayer::set_hidden_sprites` and `set_sprite_visible` select named
  PAM nested sprites **per entity**. No assumptions about plants or zombies in
  the animation core. Invalid names fail atomically.
- `Game::set_animation_hidden_sprites` and `set_animation_sprite_visible`
  expose selection through the existing Game API (no direct ECS access).
- `AnimationCatalog` loads `hidden_sprites` and `terminal_states` from TOML.
- `content/animations/original_combat.toml` defines the normal unarmored
  appearance; other costumes/equipment can be activated later.
- `death` is a terminal logical state: its last frame is held instead of
  resetting to idle after the clip finishes.
- Bevy now preserves negative affine determinant: mirrored body parts use
  signed scale instead of accidentally flipping them back.
- The original PAMs were re-decoded using corrected frame-change matrix units.
  `tools/rsb_extract/pam_convert.py` now distinguishes frame matrices from
  image-initial transforms. An integration test asserts normal-scale parts.

## Audit and limits

The original atlas mapping remains keyed by exact PAM image IDs from RTON
metadata, with 37 Peashooter and 41 zombie images.

Offline preview renders were produced by compositing the corrected decoded
layers onto the original atlas images. See `render_reference/` for static idle
frames. These are **not** screenshots of the Bevy demo. No new image indexes were
invented. Source rectangle changes are absent from both provided PAMs.

**Still limited:** `Sprite + Transform` cannot exactly reproduce affine shear.
Significant shear is now diagnosed in the visual example. Pixel-perfect PAM
requires a future full-affine quad renderer (or equivalent mesh). It is not
claimed here. This release does not alter damage, physics, or projectile sockets.

## Windows verification

```powershell
cargo test --test pam_visibility_profiles
cargo test --test original_pam_combat
cargo test
cargo run --features graphics --example original_pam_combat
```

Visual acceptance: regular green Peashooter without purple costumes, basic
unarmored zombie with visible skull/face, separate arms/legs moving coherently,
`attack` emits peas, `death` holds instead of returning to idle. For a further
geometric regression, inspect terminal messages beginning `[PAM SHEAR]`.

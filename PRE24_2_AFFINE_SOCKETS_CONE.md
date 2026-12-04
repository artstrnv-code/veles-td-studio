# pre24.2 — PAM affine mesh rendering and Conehead test

## Run

From the `pvz2_engine` root:

```powershell
cargo run --features graphics --example original_pam_combat
cargo test --test pam_affine_socket_cone
cargo test
```

## Controls

- Click **Restart: Conehead [C]** in the top-left corner to start the whole fight again with an original cone armor layer.
- `C` — same action without the mouse.
- `B` — restart with an ordinary zombie.
- `R` — restart current selected zombie variant.
- `S` — play Peashooter's attack, `Space` — toggle automatic shots.
- `W` — toggle zombie movement, `A` — eat, `D` — die, `Esc` — quit.

The cone comes from `zombie_armor_cone_norm` in the original gameplay PAM,
not from an overlaid UI icon or a synthetic sprite. No armor HP bonus was
added: this is a visual variant test only.

## Architecture

1. `pam_affine_quad` applies the **complete** composited PAM matrix to the four
   corners of a texture region. It also accounts for logical size and mirrors.
2. `Mesh2d` draws the transformed quadrilateral with the exact atlas UVs.
   Persistent render slots reuse meshes/materials and free them on replacement.
3. `DrawSprite.sprite_path` carries the nested animation names to support a
   generic attachment lookup. Socket definitions live in a TOML file.
4. `fire_pea` reads `muzzle` from the current `peashooter_mouth` sprite. No
   static world-space magic offset is used.

## Constraints

- Bevy/WGPU visual rendering must be verified on a graphics-capable PC.
- Original PAM effects marked `additive` are not yet rendered with additive
  blending; this does not affect ordinary parts but requires a later shader.
- The socket is anchored to the mouth sprite rectangle and its complete
  transform; the precise artistic emission point can be tuned in TOML.
- Existing ability/health/armor mechanics were not changed by the Conehead UI.

# pre24: original PAM combat preview

## Scope

This example uses original gameplay resources decoded from the user-provided PvZ2 **RSB v4** archive. It does **not** use the old synthesized zombie fixture.

- `content/animations/zombie_tutorial.pam.json`: authentic gameplay zombie PAM (`idle`, `walk`, `eat`, `die`), 41 image refs, 48 nested sprites, 468 main frames.
- `content/animations/peashooter_original.pam.json`: authentic Peashooter PAM, 37 images, 39 nested sprites, 144 main frames, frame 47 `use_action` event.
- `assets/atlases/ZombieTutorialGroup_1536_00.png` / `PlantPeashooter_1536_00.png`: original textures converted from mobile ETC1+A8 to RGBA PNG.
- `content/atlas_manifest_exact.toml`: 78 image regions resolved from embedded RTON resource coordinates (not guessed).
- `content/animations/original_combat.toml`: connects these assets to existing ECS definitions via `AnimationCatalog`.

**Important:** the separate `NPC_BrowncoatZombie` PAM is a non-combat presentation character, whereas this test uses the gameplay `ZombieTutorial` PAM. Realistic enemy movement and attack clips come from the latter. The test does not claim pixel-perfect replication of the original client.

## Launch

From `pvz2_engine`:

```powershell
cargo run --features graphics --example original_pam_combat
cargo test --test original_pam_combat
cargo test
```

- `Space`: toggle automatic Peashooter attack sequence.
- `S`: trigger one PAM Peashooter attack.
- `W`: toggle zombie movement.
- `A`: trigger zombie eating animation.
- `D`: trigger zombie death animation.
- `R`: reset scene.
- `Esc`: close window.

Peas are ECS projectiles, fired by the *actual* `use_action` animation event. ECS projectile collisions apply the original gameplay prototype's damage; zero health invokes the `die` PAM clip.

## Known limitations

1. Projectile origin is an approximate local mouth offset, not a proper named socket.
2. This is a **graphics demo**, not a full PvZ2 scene. Walk/eat/death transitions and costume selection still need visual validation.
3. `Sprite` decomposes affine matrices into rotation and scale; nonzero PAM shear cannot be represented exactly without a custom renderer.
4. The animation preview still redraws individual sprites every rendered frame, not optimized pooled GPU layers.
5. Zombie close-range biting currently previews the `eat` animation; damage timing requires verifying bite events.
6. Cargo/Bevy compilation and actual graphics playback **were not executed** in the build environment. Tests are supplied for Windows validation.

## Offline conversion

Source format tools under `tools/rsb_extract/` are provided for reproducibility. The original ~930 MB archive is deliberately excluded from the release. The decoded PAM JSON and source atlas PNGs are bundled, so the test does not require a separate `.obb`.

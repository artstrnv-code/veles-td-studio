# pre51 — Project PAM presentation

The optional `[presentation]` block in `project.toml` selects project-local PAM JSON catalog and atlas TOML files. The existing AnimationCatalog and Core AnimationPlayer are used in both headless and desktop hosts. Atlas texture paths remain relative to `assets/`.

```toml
[presentation]
animation_catalog = "assets/animations/catalog.toml"
atlas = "assets/animations/atlas.toml"
```

Catalog example (paths relative to the project root):

```toml
[[animation]]
definition = "shooter"
pam = "assets/animations/peashooter_original.pam.json"
initial_clip = "idle"
looping = true
```

The catalog supports existing frame markers, hidden sprites, logical state bindings and terminal states. `Game::set_spawn_animations` installs an optional shared catalog. `Game::spawn` attaches the configured player before emitting Spawned, including timeline, inventory and script spawns. Scene replacement and in-place checkpoint restore retain this host configuration; a standalone `Game::from_checkpoint` restores existing animation players, but callers must reinstall the catalog for future spawns. No checkpoint version changes. Use in-place restore for the same project, not for switching projects.

The Creator Preview uses `Game::draw_sprites`, the existing `pam_affine_quad` geometry and egui textured meshes. It preserves original layer order, UVs, tint/alpha and full affine transforms (including reflections and shear). Actor draw order is by world Y and public ID. Degenerate zero-scale and fully transparent layers are skipped; absent art retains the existing static-image or geometric fallback. Blending is normal alpha only, not additive; there is no binary PAM importer in the editor. JSON conversion remains the existing offline workflow.

Optional entity settings:

```toml
[visual]
scale = 0.45
origin = [200.0, 190.0]
```

Scale is positive (default 1), origin is in PAM units (default `[0,0]`). These parameters affect only the PAM presentation, not ECS coordinates, colliders or game balance. Existing `[visual] texture` is still supported for static art. The existing scene `[visual] background` continues to work. No background is bundled with this demo.

The `creator_demo` project uses the original peashooter and tutorial zombie assets already in `pvz_demo`; only the presentation is added to Shooter and Walker. Producer stays a placeholder; the demo still has its pre50 gameplay and timed victory. Walking uses the existing movement-state controller. Attack/death presentation is not automatically synchronized with weapon attacks/death here; the original separate TD combat demo is unchanged. The provisional bite markers from that demo were intentionally not copied. No new game-specific Rust branches were added.

# pre65–66 — Inventory presentation and projectile rendering

This release implements the requested configurable inventory and smaller projectile visuals, not the previously proposed sky-sun mechanic.

## Authoring

Open a scene in Creator → Scene settings → Inventory / Choose → Inventory appearance. Set dock, dimensions, spacing, colors, optional card background and shovel icon, and visible labels. Apply to scene TOML, Save, Preview. The same settings are used by Choose and in-game cards; docking and panel color apply to the in-game inventory bar. Card background is a stretched image; card icon is fitted preserving aspect ratio. Entity settings → Inventory → Icon selects an image for an individual card. Names are taken from entity metadata (ID fallback). Text remains visible for cards lacking icons. Card choices and availability are still handled by Inventory; presentation flags do not alter cost or cooldown. The cooldown display is remaining time and a remaining-time bar. The renderer dims unaffordable cards but does not change their gameplay validation.

```toml
[inventory.view]
dock = "top"
card_width = 108.0
card_height = 96.0
icon_size = 48.0
gap = 6.0
panel_color = [34, 39, 46]
card_color = [55, 65, 75]
selected_color = [126, 194, 255]
text_color = [245, 245, 245]
show_name = true
show_cost = true
show_cooldown = true
# card_background = "assets/textures/card.png"
# shovel_icon = "assets/textures/shovel.png"
```

The style is also available in Rust via `InventoryConfig::view` (`InventoryView`); it can be parsed and validated without eframe. The editor currently offers parameter controls, not a drag-and-drop UI layout designer or Lua-scripted HUD.

## Projectile graphics

Previously the renderer used the same radius (14 world units, clamped to screen pixels) for entities and projectiles. Now projectiles have their own visual settings, with 4 world units by default. The existing pea.png from the legacy demo was copied into the playtest; the Peashooter card icon is cropped from the existing transparent reference frame.

```toml
[visual.projectile]
radius = 4.0
texture = "assets/textures/pea.png"
color = [126, 200, 50]
```

Edit using Scene settings → Presentation → Projectile presentation. Radius is a world-unit visual radius, not the hit radius. No combat, speed, damage, collision, entity behavior or save changes. Currently one projectile visual style applies to all projectiles in a scene. A future mixed projectile project may need per-projectile profiles.

Both playtest levels now dock inventory above the board. Original missing plant art is still missing. Sunflower and Wall-nut cards have names and prices but no original icons. No dependencies added. Four Rust regression tests are written in `tests/creator_inventory_view.rs`; Cargo/rustc were unavailable in the authoring environment so compilation and interactive validation are pending.

Launch: `cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest`

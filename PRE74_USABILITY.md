# pre74 — Usability & Menu Presentation

## Stable world viewport
Normal placement errors are transient (three seconds). The controls panel always reserves a 20-point, clipped status line, independent of errors and debug labels. Cooldown space in cards remains reserved so icons no longer change size. Actual viewport size still changes with window resizing.

## Pointer hit areas
`[visual] click_radius = 25.0` on `sun` and `sky_sun` specifies a world-space pointer radius. It is optional and does not change collision or physics. The existing `click_at` remains available; `click_at_with_radius` accepts an optional per-definition radius. Only active enabled click interactions are eligible; the closest eligible object wins (higher ID breaks ties). Preview uses primary pointer press for board actions, with collection before planting/shovel. The entity form exposes the setting in Presentation.

## Menu styling
Scene settings → Presentation → Menu appearance. Change background image for Choose, panel and button colors, text colors, title size, button dimensions, titles and labels. Pause and result menus float over the board. Apply then Save; Preview to see the result. Level 07 contains an example. Existing `inventory.view` still controls Choose cards.

```toml
[visual.menu]
background = "assets/textures/modern_day.png"
choose_title = "Choose your plants"
panel_color = [34, 39, 46]
text_color = [245, 245, 245]
button_color = [55, 100, 65]
button_text_color = [255, 255, 255]
title_size = 30.0
button_width = 180.0
button_height = 42.0
start_label = "Start"
pause_title = "Paused"
resume_label = "Resume"
restart_label = "Restart"
victory_title = "Victory!"
defeat_title = "Defeat"
```

The menu configuration is declarative, not a free-positioned GUI designer or a separate main menu/campaign system. No Lua or Core simulation changes. No plant balance or asset changes. Three integration tests added, not executed: no Rust compiler in the build environment.

## Local check
- Open level 07; select plants and start.
- Click an occupied cell, try a cooling-down card and an unaffordable card. Board must not change size; status message clears after three seconds.
- Click near the outer part of stationary and falling sun. Only the nearest collectible is collected, with no simultaneous planting.
- Pause/resume, and check victory/defeat restart menu.
- Change menu colors and title in Scene settings, Apply/Save, then reload Preview.

`cargo test --no-default-features --test creator_menu_input`

`cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest`

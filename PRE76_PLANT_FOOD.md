# pre76 — Plant Food

Based on pre75 Gameplay Pack 3. Simulation Core, ECS, combat, Lua bridge and public Engine API are unchanged. This release adds no new selectable plants. The generic Creator inventory tool selects a placed object and dispatches an existing named interaction; all special ability logic and resource spending are authored in Lua. The headless `Inventory::use_interaction_tool` is available without eframe.

## Playtest
Open any of the nine levels. Each starts with 1 Plant Food, capacity 5 (test values, editable in `[resources.plant_food]`). The first authored Browncoat spawn group in each level is replaced by food carriers with identical combat stats and schedules. They have a green highlight and drop an animated leaf on death. Click the leaf to collect it; at capacity it remains on the board until picked up or expired. Click the Plant Food card and then a planted target. Escape, clicking the same card or choosing another card cancels selection. A successful use deselects the tool; empty cells, unsupported plants, an empty bank and plants already performing their special ability do not consume a charge. Collectibles still have click priority, so a sun overlapping a target may be collected first.

## Abilities
- Peashooter: 60 normal-damage shots in 2 seconds, original plantfood clip and Gatling layers.
- Repeater: 90 shots in 2 seconds, then a 400-damage pea. Giant pea currently shares the generic projectile renderer.
- Snow Pea: initial lane chill for 5 seconds and 60 snow bolts in 2 seconds.
- Sunflower / Twin Sunflower: 6 / 10 collectible suns (150 / 250 total). Normal production timer is reset.
- Wall-nut: 1200 armor (twice the current playtest base HP, not the original game's absolute HP scale), three original shell damage appearances.
- Potato Mine: arms after the short special animation and creates up to two armed mines in distinct free, unblocked cells. New mines claim their cells using existing Lua placement API. Clones cannot be fed again in this release.
- Laser Bean: 1800 damage to all living enemies ahead in the same row, with original plantfood clip and target impact effects.
- Cherry Bomb and Tumbleweed are deliberately unsupported.

Original Plant Food leaf icon was cropped from the supplied RSB UI_AlwaysLoaded_1536 RGBA atlas, and pickup idle PAM (60 frames) decoded from LevelCommon_Common. 12 original regions reuse LevelCommon_1536_00.png. No generated art. Plants use the existing original Plant Food clips; transitions and frame-exact synchronization of special effects remain approximations. No invulnerability during special ability, no universal full heal, no paid purchase of Plant Food. Numbers are provisional, normal plant stats remain unchanged. Special attack timings and parameters are editable through TOML.

## Authoring
`[inventory.view.interaction_tool]` defines `label`, `action`, `resource` and optional `icon`. Creator: Scene settings → Inventory / Choose → Inventory appearance. The tool works with any named action registered by the target Lua component. `[components.plant_food]` selects mode and parameters. The generic drop and grid-claim components can be reused. Lua uses `engine.interaction_configure`, `on_interaction`, `scene_spend`, `state_set`, `spawn`, `equip_armor`, `set_sprite_visible` and existing damage/projectile commands. A scratch table on the detached scene snapshot reserves resource/cells within one dispatch to avoid double spending. No mutation of Rust scene state occurs except through existing queued commands.

## Validation
Actual Lua 5.4 library syntax checks and all five mock scripts passed; 73 TOML files parsed, 20 catalog profiles and 780 atlas regions checked, nine scenes checked. Original wallnut armor states and pickup rendered offline. Three native integration tests authored but not run: Cargo and native windowing are unavailable here. Check native compilation, frame alignment and balance on Windows. Use `cargo test --no-default-features --features creator --test plant_food` to run native regression tests and `cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest` to launch.

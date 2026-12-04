## Current release — 0.1.0-pre91 Project Compiler

See [PRE91_PROJECT_COMPILER.md](PRE91_PROJECT_COMPILER.md) for portable export.

## Previous release — 0.1.0-pre90 Campaign & Level Editors

See [PRE90_CAMPAIGN_LEVEL_LAYERS.md](PRE90_CAMPAIGN_LEVEL_LAYERS.md) for authoring workflows, render layers and verification limits.

## Previous release — 0.1.0-pre89 ScrollCanvas & World Maps

See [PRE89_SCROLL_CANVAS_WORLD_MAPS.md](PRE89_SCROLL_CANVAS_WORLD_MAPS.md) for map authoring, displacement fix, tests and limitations.

## Previous release — 0.1.0-pre88 Gameplay & UI Polish

See [PRE88_GAMEPLAY_UI_POLISH.md](PRE88_GAMEPLAY_UI_POLISH.md) for changes, tests and limitations. Previous campaign API: [PRE87_CAMPAIGN_CORE.md](PRE87_CAMPAIGN_CORE.md).

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- --campaign projects/pvz_playtest
```

## Previous release — 0.1.0-pre86 Primal Defense Pack

See [PRE86_PRIMAL_DEFENSE.md](PRE86_PRIMAL_DEFENSE.md) for the current changes, verification status and limitations. The historical pre71 guide below is retained for reference.

Full source archive. See [PRE71_GAMEPLAY_PACK.md](PRE71_GAMEPLAY_PACK.md).

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest
```

Open `scenes/level_03.toml` and select all six cards. Enable **Debug labels**
in Preview if object names and health bars are needed.

## pre70 — Wall-nut & falling sun

Both PvZ Playtest levels now have recurring falling collectibles and a three-stage Wall-nut presentation. See [PRE69_70_SKY_WALLNUT.md](PRE69_70_SKY_WALLNUT.md). Launch with `cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest`.

## pre68 — Field layout

Open a scene → **Scene settings → Field layout** to import a background and mark the planting grid directly on it. Choose **Align image to existing grid** to keep the game geometry. See [PRE68_FIELD_LAYOUT.md](PRE68_FIELD_LAYOUT.md) for the Modern Day source link and limitations.

## pre67 — Sunflower presentation

Sunflower now has temporary animated art and an inventory icon; production uses the existing collectible and optional one-shot animation. See [PRE67_SUNFLOWER.md](PRE67_SUNFLOWER.md).

## pre66 — Inventory appearance & projectile graphics

Open a level, then **Scene settings → Inventory / Choose → Inventory appearance**. Set card layout and graphics; use **Projectile presentation** for the independent projectile size and image. See [PRE65_66_INVENTORY_PRESENTATION.md](PRE65_66_INVENTORY_PRESENTATION.md).

## pre64 — Collectibles, lane defenses & shovel

Open `projects/pvz_playtest`, choose a level and press Preview. Sunflowers spawn clickable sun; each lane has a one-use mower. Select Shovel to remove a placed entity. See [PRE63_64_PLAYTEST_TOOLS.md](PRE63_64_PLAYTEST_TOOLS.md).

## pre62 — First PvZ playtest

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest
```

Open `scenes/level_01.toml` in Creator and press Preview. Choose three cards, start, and place entities. Two editable levels with actual world-based victory/defeat rules, a Wall-nut and a Conehead with real armor. See `PRE61_WORLD_RULES.md` and `PRE62_PVZ_PLAYTEST.md`.

## pre58 — Scene & Wave Editor

Select a scene in Creator and open **Scene settings** or **Waves**. Validate, Apply to scene TOML, Save, then Preview. See [PRE57_SCENE_EDITOR.md](PRE57_SCENE_EDITOR.md), [PRE58_WAVE_EDITOR.md](PRE58_WAVE_EDITOR.md), [TEST_REPORT_PRE58.md](TEST_REPORT_PRE58.md).

## pre56 — Animation Events & Combat Components

Start: `cargo run --no-default-features --features creator --bin veles-creator`

Creator Demo now uses Lua components for marker-driven attacks and death cleanup. See [PRE55_ANIMATION_EVENTS.md](PRE55_ANIMATION_EVENTS.md), [PRE56_COMBAT_COMPONENTS.md](PRE56_COMBAT_COMPONENTS.md), and [TEST_REPORT_PRE56.md](TEST_REPORT_PRE56.md). Original Sunflower and sun assets are not present in the supplied archive. Rust compilation and graphical verification remain pending.

## pre54 — Asset Browser & Animation Editor

Start: `cargo run --no-default-features --features creator --bin veles-creator`

Use Assets to navigate folders, import files and inspect images. Use Animations to inspect PAM clips, scrub frames and apply entity scale/origin to a TOML draft. See [PRE53_ASSET_BROWSER.md](PRE53_ASSET_BROWSER.md), [PRE54_ANIMATION_EDITOR.md](PRE54_ANIMATION_EDITOR.md) and [TEST_REPORT_PRE54.md](TEST_REPORT_PRE54.md). Compilation and GUI verification remain pending.

## pre52 — PAM presentation & preview context

Start: `cargo run --no-default-features --features creator --bin veles-creator`

See [PRE51_PAM_PRESENTATION.md](PRE51_PAM_PRESENTATION.md) and [PRE52_PREVIEW_CONTEXT.md](PRE52_PREVIEW_CONTEXT.md). The bundled Creator demo now includes original PAM assets for Shooter and Walker. Isolated previews inherit entry-scene resources. Rust compilation and GUI testing of this release are pending local verification.

## pre50 — Creator Tool

Start: `cargo run --no-default-features --features creator --bin veles-creator`

See `PRE49_CREATOR.md` and `PRE50_PREVIEW_INVENTORY.md`. Rust compilation and GUI testing of this release remain pending.

# VelesTDstudio 0.1.0-pre48 — Profiling & Host API

Combined pre47–pre48 release: [opt-in diagnostics](PRE47_PROFILING.md) and [recommended host API](PRE48_HOST_API.md). Includes detached world/object snapshots, phase timings, JSON CLI reports and diagnostic Lua stepping. No changes to gameplay assets or checkpoint formats.

```powershell
cargo run --no-default-features -- --version
cargo run --no-default-features -- --project projects/neutral_demo --ticks 300 --profile-json
cargo test --test host_api --no-default-features
.\tools\check_core.ps1
```

See `TEST_REPORT_PRE48.md` for verification and limits. This is a source release, not a validated binary.

---

# VelesTDstudio 0.1.0-pre46 — Project System & TD Toolkit

Combined pre45–pre46 release: [project manifest and runtime](PRE45_PROJECT_SYSTEM.md), [optional TD toolkit and legacy project separation](PRE46_TD_TOOLKIT.md). Existing PvZ data lives in `projects/pvz_demo`; a new neutral project is supplied at `projects/neutral_demo`.

```powershell
# Neutral engine (no PvZ adapter or optional lane-combat toolkit)
cargo run --no-default-features -- --project projects/neutral_demo --ticks 30
cargo test --no-default-features
# Optional reusable toolkit, without PvZ
cargo check --no-default-features --features td-toolkit
# Full historical regression suite / graphical demo
cargo test
cargo run --features graphics --example original_pam_combat
```

The default feature enables historical demo compatibility; `--no-default-features` explicitly selects a neutral build. The generic manifest loader always starts with explicit project-owned faction rules. The project and toolkit boundaries are Cargo features/modules, not independently published crates. The full development archive retains existing user-imported demo assets. Rust compilation, tests and graphics remain unverified in the editing environment.

---

# VelesTDstudio 0.1.0-pre44 — Unified Scene & Combat Pipeline

Combined pre43–pre44 release: [Game-owned board scene](PRE43_UNIFIED_SCENE.md) and [shared tick combat pipeline](PRE44_COMBAT_PIPELINE.md). Board economy, wave timeline, pause, scene clock and catch-up time live in Game. Animated attacks use the same tick and exclusive actor attack ownership. Checkpoint v4 / board session v3, with legacy read paths. The specific animated attack scheduler remains host-owned.

```powershell
cargo test --test board_level
cargo test --test animated_combat
cargo test --test multi_lane_combat
cargo test
cargo run --features graphics --example original_pam_combat
```

Rust compilation, tests and graphical execution are unverified in the editing environment.

---

# VelesTDstudio 0.1.0-pre42 — Spatial Index & Core Audit

Combined pre41–pre42 release: [spatial broad phase](PRE41_SPATIAL_INDEX.md) and [core audit](PRE42_CORE_AUDIT.md). Automatic weapon targeting, contacts and swept projectile queries use transient indexes; exact geometry and event ordering remain in the existing systems. New neutral world constructor, shared predicate pipeline and iterative transform propagation. Checkpoint format v3 unchanged.

```powershell
cargo test --lib spatial::tests
cargo test --test spatial_core
cargo test
```

Rust compilation, test execution and runtime benchmarks remain unverified in the editing environment. See the audit for remaining integration gaps.

---

# VelesTDstudio 0.1.0-pre40 — Interactions & Persistent Lua State

Combined pre39–pre40 release: [universal interactions](PRE39_INTERACTIONS.md) and [persistent Lua state](PRE40_SCRIPT_STATE.md). Checkpoint v3 stores both, while reading historical v1/v2. No project-specific game mechanics or assets changed.

```powershell
cargo test --test interactions_state
cargo test --test lifecycle_placement
cargo test --test checkpoints
cargo test --test lua_runtime_stability
cargo test
```

Rust compilation and test execution remain unverified in the editing environment.

---

# VelesTDstudio 0.1.0-pre38 — Lifecycle & Game Placement

Combined pre37–pre38 release: [entity lifecycle](PRE37_LIFECYCLE.md) and [Game-owned placement](PRE38_PLACEMENT_RUNTIME.md). The playable board uses the Game grid, now included in v2 checkpoints. Lua receives six new placement commands and an `on_death` hook. No new project-specific gameplay or assets.

```powershell
cargo test --test lifecycle_placement
cargo test --test board_level
cargo test --test checkpoints
cargo test --test lua_entity_lifecycle
cargo test
cargo run --features graphics --example original_pam_combat
```

Rust compilation and test execution remain unverified in the editing environment.

---

# VelesTDstudio 0.1.0-pre36 — Checkpoints & Session Integration

Combined pre35–pre36 release: [Game checkpoint API](PRE35_CHECKPOINTS.md) and [board session integration](PRE36_INTEGRATION.md). Save and restore the simulation and playable board from Rust without replaying actor registration. The asset catalog, Lua VM and UI remain host-owned. No new game mechanics or keyboard controls.

```powershell
cargo test --test checkpoints
cargo test --test board_level
cargo test
cargo run --features graphics --example original_pam_combat
```

Rust compilation and tests have not been executed in the release editing environment.

---

# VelesTDstudio 0.1.0-pre34 — Scene Runtime & Lua Scene API

Combined pre33–pre34 release: [Scene rules and lifecycle](PRE33_SCENES_RULES.md) and [Lua Scene API](PRE34_LUA_SCENE_API.md). The existing animated board uses the shared scene rules and Space to pause/resume.

```powershell
cargo test --test scenes
cargo test --test board_level
cargo test --test lua_runtime_stability
cargo test
cargo run --features graphics --example original_pam_combat
```

Rust compilation and tests have not been executed in the release editing environment.

---

# VelesTDstudio 0.1.0-pre32 — Collision, triggers & abilities

Combined pre31–pre32 release: [Collision API](PRE31_COLLISION_TRIGGERS.md) and [Ability API](PRE32_ABILITIES.md). The existing playable board and content are unchanged.

```powershell
cargo test --test collision_triggers
cargo test --test paid_abilities
cargo test --test abilities_events
cargo test
cargo run --features graphics --example original_pam_combat
```

---

# VelesTDstudio 0.1.0-pre30 — Universal placement

Optional headless placement toolkit: validated grid geometry, named layers, rectangular footprints, blocked cells, atomic relocation and explicit lifecycle cleanup. Integrated into the playable board without changing its content or controls.
See [PRE30_PLACEMENT.md](PRE30_PLACEMENT.md).

```powershell
cargo test --test placement
cargo test --test board_level
cargo test --test resources_timers
cargo test
cargo run --features graphics --example original_pam_combat
```

---

# VelesTDstudio 0.1.0-pre29 — Resources & Timers

Generic Rust resource and fixed-tick timer APIs, integrated into the playable board.
See [PRE29_RESOURCES_TIMERS.md](PRE29_RESOURCES_TIMERS.md).

```powershell
cargo test --test resources_timers
cargo test --test board_level
cargo test
cargo run --features graphics --example original_pam_combat
```

---

# VelesTDstudio 0.1.0-pre28 — Playable board

P: plant under the cursor. R: restart. L: playable level. B/C/M: old debug scenes.
Editable waves and sun economy in `content/board_level_demo.toml`.
See [PRE28_PLAYABLE_BOARD.md](PRE28_PLAYABLE_BOARD.md).

```powershell
cargo run --features graphics --example original_pam_combat
cargo test --test board_level
cargo test
```

---

# VelesTDstudio 0.1.0-pre27 — Multi-lane combat

One animation-driven combat controller for multiple participants and logical lanes.
Press **M** in the original PAM combat example to run the multi-lane scene.
**B/C** return to the original Browncoat/Conehead duel.
See [PRE27_MULTI_LANE_COMBAT.md](PRE27_MULTI_LANE_COMBAT.md).

```powershell
cargo test --test multi_lane_combat
cargo test --test animated_combat
cargo test --test equipment
cargo run --features graphics --example original_pam_combat
```

---

# VelesTDstudio 0.1.0-pre25 — Animation-driven attack and damage

Real Peashooter projectile hits, automatic contact eating, health/death and a reusable headless combat adapter. See [PRE25_ANIMATED_COMBAT.md](PRE25_ANIMATED_COMBAT.md).

```powershell
cargo test --test animated_combat
cargo run --example animated_combat_demo
cargo run --features graphics --example original_pam_combat
```

---

# VelesTDstudio 0.1.0-pre24.4 — PAM matrix and walk loop hotfix

Fixed original matrix ordering and looping at authored stop markers. See [PRE24_4_MATRIX_LOOP_FIX.md](PRE24_4_MATRIX_LOOP_FIX.md).

```powershell
cargo test --test pam_matrix_loop_regression
cargo run --features graphics --example original_pam_combat
```

---

# VelesTDstudio 0.1.0-pre24.3 — Bevy 0.20 compatibility hotfix

Use the original PvZ2 resources to render a data-driven Peashooter/Browncoat
combat scene with **exact PAM affine mesh geometry**, a named `muzzle` socket
for the current animation frame, and a clickable **Restart: Conehead [C]** button.

```powershell
cargo run --features graphics --example original_pam_combat
cargo test --test pam_affine_socket_cone
cargo test
```

`C` — restart with cone, `B` — normal zombie, `R` — restart current variant.
Details and remaining limitations: [PRE24_2_AFFINE_SOCKETS_CONE.md](PRE24_2_AFFINE_SOCKETS_CONE.md).

---

**pre22**: Generic PAM Catalog (decoded JSON, TOML mapping); see `PRE22_PAM_RUNTIME.md`.

# VelesTDstudio — 0.1.0-pre18

Independent 2D Creator Tool runtime. In this milestone: entity-scoped Lua behaviors
(`on_spawn`, `on_update`, `on_despawn`) with deterministic fixed-step dispatch.
See [`PRE18_LUA_BEHAVIORS.md`](PRE18_LUA_BEHAVIORS.md).

```powershell
cargo test --test lua_entity_lifecycle
cargo run --example lua_lifecycle_demo
cargo test
```

---

# VelesTDstudio 0.1.0-pre17

Next step in the universal 2D Creator Tool: Lua scripting for waypoint movement
and projectile trajectories. See [PRE17_LUA_MOVEMENT.md](PRE17_LUA_MOVEMENT.md).

```powershell
cargo test --test lua_movement_trajectory
cargo run --example lua_path_demo
cargo test
```

---

# VelesTDstudio — 0.1.0-pre16

Universal 2D Creator Tool / ECS runtime with optional TD-style building blocks.

```powershell
cargo test --test path_trajectory
cargo run --example path_trajectory_demo
cargo test
cargo run --features graphics --example visual_demo
```

Movement and projectile changes: [PRE16_MOVEMENT_TRAJECTORY.md](PRE16_MOVEMENT_TRAJECTORY.md).
Architecture: [VELESTDSTUDIO_SPEC.md](VELESTDSTUDIO_SPEC.md).

---

# VelesTDstudio — 0.1.0-pre15

Universal 2D Creator Tool and ECS runtime. No hard-coded plant/zombie classes.
The historical Cargo crate and archive folder still use `pvz2_engine` for update compatibility.

New in pre15: automatic targeting can evaluate named Lua predicates safely on read-only
candidate snapshots during a fixed simulation tick.

```powershell
cargo test --test lua_auto_targeting
cargo run --example lua_targeting_demo
cargo test
cargo run --features graphics --example visual_demo
```

See `PRE15_LUA_TARGETING.md` and `VELESTDSTUDIO_SPEC.md`.

---

# VelesTDstudio — 0.1.0-pre14

**pre14:** composable detection, filter and selection of targets. A generic TD targeting demo is included without PvZ assets.

```powershell
cargo test --test targeting
cargo run --example targeting_demo
cargo test
cargo run --features graphics --example visual_demo
```

Configuration and API: [PRE14_TARGETING.md](PRE14_TARGETING.md). Project direction: [VELESTDSTUDIO_SPEC.md](VELESTDSTUDIO_SPEC.md).

---

> **Проект переименован в VelesTDstudio.** Целевая архитектура и границы продукта: [VELESTDSTUDIO_SPEC.md](VELESTDSTUDIO_SPEC.md). Существующий исходный код 0.1.0-pre13 ещё использует историческое имя для совместимости.

# PvZ2 Engine — 0.1.0-pre13

**New in pre13:** user-side Android OBB importer and corrected anchored projectile spawn in the graphics preview.

```powershell
cargo run -- --scan-obb path/to/main.obb
cargo run -- --import-obb path/to/main.obb imported_obb
cargo run --features graphics --example visual_demo
```

The engine archive still ships **no original PvZ2 data**. The importer extracts a local cache from the user's own `.obb`. See [PRE13_IMPORTER.md](PRE13_IMPORTER.md).

---

# PvZ2 Engine — 0.1.0-pre8 (headless)

**Новые подсистемы:** Lua Event Bridge и универсальные способности с кулдауном. Команды `cargo test`, `cargo run --example ability_demo`. Детали и ограничения: [PRE8_EVENTS_ABILITIES.md](PRE8_EVENTS_ABILITIES.md).

Внутренняя папка архива всегда называется `pvz2_engine` для распаковки поверх проекта. Старые файлы при распаковке не удаляются автоматически.

**Статус:** полная сборка pre8 на машине подготовки не выполнена; результаты интеграции ожидаются от Cargo на Windows.

---

# PvZ2 Engine — 0.1.0-pre7 (headless)

Основной запуск: `cargo run` (диагностические сценарии, включая combat).
Отдельная боевая демонстрация: `cargo run --example combat_demo`.
Автоматические тесты: `cargo test`.

В `pre7` добавлена универсальная система автоатак и ECS-снарядов. Описание TOML, Lua/Rust API и ограничений: [PRE7_COMBAT.md](PRE7_COMBAT.md).

**Примечание:** полная компиляция с Bevy/Lua не выполнена в среде подготовки из-за отсутствующих зависимостей Cargo. Предыдущая версия pre6 подтверждена пользователем на Windows (26/26 автоматических тестов).

---

# PvZ2 Engine — 0.1.0-pre6 (headless)

**Demo self-test:** `cargo run` (or `cargo run -- content/peashooter.toml content/browncoat.toml`).
The executable reports `TEST SUCCESS` / `TEST FAILED` and exits with the corresponding code.
For the full Rust suite use `cargo test`. See [PRE6_DIAGNOSTICS.md](PRE6_DIAGNOSTICS.md).

# PvZ2 Engine — 0.1.0-pre1 (headless prototype)

**Status: source preview, NOT compilation-tested in this environment.**

This is the first narrow executable slice of the agreed Rust/Bevy architecture. It is **not** a rebuilt PvZ2 game yet.

## What's implemented

- `bevy_ecs` 0.20 World with `Identity`, `Health`, `Attack`, `Velocity`, and `WorldPosition` components.
- Data-driven definitions parsed once from TOML into a registry with numeric keys.
- Both plant and zombie tags can coexist: no enforced single object category.
- `GameApi` accepts domain commands (`set_damage`, `deal_damage`) independently of Bevy internals.
- `mlua` binds equivalent Lua commands (`engine.set_damage`, `engine.deal_damage`), queueing them for controlled application.
- Headless deterministic-step prototype with 30 or 60 TPS and seconds-based movement.
- Independent grid/world conversion with nearest-cell rounding.
- Basic tests for damage, hybrid tags, tick-rate consistency, coordinate conversion, and Lua commands.

## Running (with Rust toolchain installed)

```sh
cargo test
cargo run -- content/peashooter.toml content/browncoat.toml
```

The example should print loaded definitions, attack damage and zombie HP/position. It does not open a window.

## Project structure

- `src/api.rs`: public command vocabulary
- `src/content.rs`: TOML -> validated runtime definition registry
- `src/core.rs`: ECS game world and fixed-step processing
- `src/scripting.rs`: Lua adapter, no direct access to Bevy World
- `content/`: example definitions
- `scripts/`: example gameplay script
- `tests/`: initial regression tests

## Critical limitations / next release

- **No Bevy renderer, combat collision, planting, animations, PAM linkage, hot reload, formula parser, script-level `match` or multi-VM scheduling yet.**
- The Lua demo currently substitutes numeric entity IDs into a script template. This is a scaffold only; future bindings will return typed handles.
- The runtime registry is prepared in memory, but content caching / serialization of a baked package is not implemented.
- No native Windows/Android build is attached; only portable Cargo sources.
- No original game art shipped in this project. Resource converters and import integration will be a separate milestone.
- Original PvZ2 game balance values in example TOML are placeholders and have not been verified against APK/OBB.

## Architecture notes

- Runtime ECS types are private to engine implementation. Lua never obtains raw `Entity` or `World`.
- `ObjectId` is a stable application-level handle within an active game session.
- `GameApi` is the domain command producer shared by Rust and Lua; commands are consumed at a tick boundary.
- Content definitions are common immutable templates; per-entity health and damage live in ECS components.
- This prototype has one Lua VM. Multi-VM execution requires explicit scheduling and snapshot/command protocols in a later milestone.

## Build verification status

This environment has no `cargo` or `rustc`, so Rust compilation, `cargo test`, and Windows/Android executable launches were **not performed**. TOML syntax was checked using Python's `tomllib`. Treat API signatures as provisional until a real compilation pass succeeds.

## pre2: независимый Formula Compiler

Добавлен `src/formula.rs`. Его можно проверить **без скачивания Cargo-зависимостей**:

```sh
rustc --edition=2024 --test src/formula.rs -o formula_tests
./formula_tests
```

Подробности и ограничения: [FORMULA_API.md](FORMULA_API.md).

Полный `cargo test` не выполнялся из-за отсутствующих зависимостей Bevy, mlua и др.

## pre3: content compiler and combat/status ECS foundations

See [PRE3_ARCHITECTURE.md](PRE3_ARCHITECTURE.md) for exact guarantees and limitations.
This release is **not compilation-tested** with Bevy/mlua. The pre2 formula compiler is retained.


## pre4 animation system

See [`PRE4_ANIMATION.md`](PRE4_ANIMATION.md) for PAM import, ECS playback and known limits. The original Peashooter sample is at `content/animations/peashooter.pam.json`. The rendering backend is not implemented yet.

## pre5 foundation

See [PRE5_FOUNDATION.md](PRE5_FOUNDATION.md) for hierarchy, movement, collisions,
factions and the fixed-tick headless runner. **Bevy/Lua integration tests were not
run for this source release** because Cargo dependencies are unavailable here.

## pre11: experimental PAM atlas texture preview

The archive now includes two original Peashooter atlas PNG pages and **37 provisional** PAM-to-atlas mappings in `content/atlas_manifest.toml`. These are inferred from sprite sizes and image pixels, not recovered from the game's packing metadata; see `PRE11_ATLAS.md` and the numbered contact sheet in `content/atlas_debug/`.

```powershell
cargo test
cargo run --example visual_data_check
cargo run --features graphics --example visual_demo
```

Press **T** inside the Bevy window to compare experimental textured layers against the previous debug markers. Missing original transparent padding and ambiguous small-sprite IDs can still cause visible misalignments.

## pre12: manual PAM attack (Bevy graphics)

```powershell
cargo run --features graphics --example visual_demo
```

Press **S** to fire once; the projectile is created on the real PAM
`use_action` frame. **P** pauses, **+/-** adjusts speed, and **R** resets
the `idle` clip. See `PRE12_ANIMATION_FIRE.md`.


See `PRE19_PROJECT_LUA.md` for TOML-based Lua behavior bindings.

## pre20: isolated lifecycle script faults

See [`PRE20_LUA_STABILITY.md`](PRE20_LUA_STABILITY.md).


## pre21: Lua diagnostics (opt-in)

`Game::step_scripted_diagnostic(&lua)` reports isolated global listener, Lua factory, and entity lifecycle faults. See [`PRE21_LUA_DIAGNOSTICS.md`](PRE21_LUA_DIAGNOSTICS.md).

## pre23 — Animated zombie fixture

`cargo run --features graphics --example zombie_pam_visual` shows a synthetic multilayer PAM zombie, with idle/walk/attack/death controls. See `PRE23_ANIMATION_CONTROLLER.md`.


## pre26

See [PRE26_ARMOR_DAMAGE.md](PRE26_ARMOR_DAMAGE.md) for armor, damage visuals, Lua API and original projectile texture.

## pre60 — Entity & Component Editor

`cargo run --no-default-features --features creator --bin veles-creator`

Open an entity and use **Entity settings**; Apply, Save and Preview. Use
**Validate code** for Lua/TOML diagnostics and **Lua API** for signatures.
See PRE59_ENTITY_EDITOR.md, PRE60_COMPONENT_EDITOR.md and TEST_REPORT_PRE60.md.

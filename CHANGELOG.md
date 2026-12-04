# pre92 Stage 3 — Public repository cleanup

- Disable legacy PvZ demo by default and gate local game integration tests.
- Keep neutral project as the default editor and campaign example.
- Add neutral VPAK regression and retain the portable VPROJ fixture.
- Add an additive Git ignore/index cleanup script; local assets and remote license are preserved.
- Native compilation not verified in the patch environment.

# pre92 — VPROJ foundation (stage 1)

- Add standalone VPROJ packing, validation and extraction CLI.
- Preserve editable sources and add SHA-256 manifest.
- Eight Python tests passed; all 625 Playtest files round-tripped unchanged.
- Rust integration and repository separation pending.

# pre91.1 — Compiler Bugfix

- Fix mlua 0.12 ChunkMode import path using the existing entity editor API.
- Explicitly type eight stroke widths as f32 for future Rust compatibility.
- Extend Lua compiler regression test to reject binary input.
- Native compilation and tests not executed in this environment.

# pre91 — Project Compiler & Standalone Runtime

- Add Build Project GUI and CLI, standalone graphical host, conservative VPAK export and Lua bytecode loading.
- Extract resources to temporary directory, preserve campaign saves separately.
- Add headless export regression tests; native compilation and Windows launch not verified.

## 0.1.0-pre90 — Campaign Editor, Level Editor & Render Layers

- Add campaign map authoring with ScrollCanvas, world/level and decoration editing.
- Add initial entity layout with explicit grid placement and free world-coordinate placement, static PAM previews.
- Add wave group ordering and configurable relative arrival delays.
- Add declarative render priorities and entity layer selection; assign Spikerock variants to ground_objects.
- Preserve old scenes; 16 Lua suites and 53 component syntax checks passed. Native build/tests and GUI not verified.

## 0.1.0-pre89 — ScrollCanvas, World Maps & Ankylosaurus fix

- Add renderer-neutral 2D canvas viewport, camera state, hit testing and eframe input/paint adapter. Keep ScrollList fallback for campaigns without maps.
- Add optional authored campaign map geometry and decorations; connect all 30 levels in three custom maps using 24 original atlas crops. Keep existing progress IDs and scenes.
- Replace Ankylosaurus zombie teleport with a configurable fixed-tick slide owned by the impact receiver; retain plant shifts and final displacement.
- All 15 Lua mock suites passed; add native canvas and displacement regression tests (not run: no Rust toolchain). See PRE89_SCROLL_CANVAS_WORLD_MAPS.md.

## 0.1.0-pre88 — Gameplay & UI Polish

- Add world-coordinate pointer targets and shared reticle resolution; enable precise Banana aiming, including visible sidewalk points. Escape cancels active tools before leaving a level.
- Add authored camera zoom/offset and consistent clipping/inverse pointer transform. Set playtest scenes to 1.2 zoom and align perched pterodactyl home with the right edge; retain original dinosaur PAMs.
- Refresh campaign artwork using seven original UI crops, center short lists, replace technical scroll slider with a painted rail, and polish world/level cards. Preserve campaign IDs and progress.
- 15 Lua suites passed; native Rust and GUI unverified. See PRE88_GAMEPLAY_UI_POLISH.md.

## 0.1.0-pre87 — Campaign Core & Main Menu

- Add renderer-independent campaign, screen navigation, progress and scroll-list models; integrate separate campaign host with existing scene Preview.
- Add three test worlds with all 30 existing levels and six original menu/map art crops; keep all existing gameplay content unchanged.
- Add CLI campaign listing/simulation, Creator launch button and campaign TOML editing. Add native regression tests (not run: no Rust toolchain).
- All 14 Lua mock suites and static campaign/asset checks passed. See PRE87_CAMPAIGN_CORE.md for limitations.

## 0.1.0-pre86 — Primal Defense Pack

- Add four Primal plants, three Jurassic walker variants, original rock and blast effects, armed mine clones, and test scenes 29–30.
- Add configurable projectile impact and mine clone definition to shared Lua components; extend the pterodactyl's existing ground-walker allowlist. Primal Wall-nut uses existing crush resistance.
- Import eight original PAM files, six decoded atlases and 233 exact regions. All 14 Lua mock suites and static graphics checks passed. Rust and GUI not tested. See PRE86_PRIMAL_DEFENSE.md.

## 0.1.0-pre85 — Jurassic Marsh Pack & Hypno Bugfix

- Add five neutral dinosaur modes, Perfume-shroom and perfume cloud, with original PAM profiles and levels 25–28.
- Add generic free-object positioning and grid-shift APIs, with identity-preserving placement semantics.
- Guard deferred commands against in-batch despawns and suppress stale per-entity hooks; guard Hypno-shroom spawn/animation callbacks.
- All 13 Lua mock suites and graphics validators passed. Previous 24 scenes and 137 entity TOMLs unchanged. Native compilation and interactive testing not performed. See PRE85_JURASSIC_MARSH_HYPNO_FIX.md.

## 0.1.0-pre84.1 — Original PAM Integration

- Import 16 original PAM files, 10 RGBA atlases and 666 atlas regions from the supplied split RSB; replace 17 temporary animation profiles and provide five effect assets for later hooks.
- Add original Hypno-shroom icon, adjust visual scale/origin, bind original idle/walk/fly/attack/death labels and expose additional special clips. Optional carried-sprite removal and Plant Food presentation use the existing Engine API.
- Preserve pre84 mean attack rate, all existing entity stats and 24 scene files. No runtime Rust implementation changes; synchronize the release constant.
- All 12 Lua mock suites passed. Static graphics validator and offline reference rendering passed; native Rust and GUI untested. See PRE84_1_ORIGINAL_PAM_INTEGRATION.md for limitations.

## 0.1.0-pre84 — Special Zombie Pack (gameplay prototype)

- Add Disco-tron, Disco Jetpack, Bug Zombie, ZCorp Consultant/HelpDesk, Chicken Wrangler, Weasel Hoarder, chickens, weasels and Hypno-shroom.
- Reusable Lua formation, swarm, carrier, airborne and lane-shift behaviors; inherited hypnosis, bite conversion and Plant Food.
- Add levels 21–24 and temporary existing PAM stand-ins. Original new assets are absent from the base archive.
- All 12 Lua mock suites passed; native build and interactive testing not performed. See PRE84_SPECIAL_ZOMBIE_PACK.md for limitations.

## 0.1.0-pre83.1 — Core API bugfix

- Restore the three missing TD adapter methods in `Game`: `timeline`, `install_runtime_scene`, `report_scene_loaded`.
- Validate scene, timeline and clock before installation; preserve entities and placement for legacy checkpoint migration.
- Add a regression test for scene-loaded events. No gameplay or asset changes.
- Static inspection and archive integrity checked; Rust compilation/tests not run (toolchain unavailable).

## 0.1.0-pre82 — Utility & Manual Artillery Pack

- Four original plants: Intensive Carrot, Lemonaid, Cran Jelly, Banana Launcher; three new Power Mints and two scenes.
- Reusable Lua death records, healing, targeted projectiles, rolling goo, hypnosis; generic signed health adjustment and pointer/cell prerequisites.
- Original PAM graphics; existing simulation and prior scene schedules retained. See PRE82_UTILITY_PACK.md for adaptations and verification.

## 0.1.0-pre81 — Presentation fixes

- Raise the existing idle/walk playback rates from 0.90 to 0.95; attack timing and simulation unchanged.
- Reduce both sun visual scales from 0.52 to 0.44; preserve the 52-unit click radius.
- Play the original Shadow Peashooter projectile `animation4` as a temporary beam effect on the powered attack marker, including Conceal-mint. Damage and slow are unchanged.
- No simulation or Engine API changes. See PRE81_PRESENTATION_FIXES.md.

## 0.1.0-pre79 — Animation Timing & Visual Polish

- Trial state-specific playback rates, render-only smoothing, marker-timed sun production and shadow attacks.
- Sun scale increased 2.6x; larger hit area. Removed or feature-gated unused Rust helpers.
- See PRE79_ANIMATION_POLISH.md for verification and limitations.

## 0.1.0-pre78 — Power Mints

- Seven original Power Mints and summoned Spikerock; seven active family groups, original 14-family reference table.
- Reusable Lua mint source/member components and existing formula API; original PAM intro/loop/outro, two test scenes.
- No Core changes; see PRE78_POWER_MINTS.md for adaptations and verification.

# pre77 — Shadow Family

- Six original shadow plants, grid aura, poison contagion, leaf regeneration, lobbed attacks and six Plant Food behaviors. Two new levels. Core and Lua API unchanged. See PRE77_SHADOW_FAMILY.md.

# pre76 — Plant Food

- Generic resource interaction tool, collectable Plant Food and eight plant-specific Lua abilities. Original leaf PAM, armor layers and icon. All nine levels opt in. Core and Lua bridge unchanged. See PRE76_PLANT_FOOD.md.

# pre75 — Gameplay Pack 3

- Original Laser Bean and Tumbleweed, lane attacks, swept rolling impacts, bounce, optional knockback/stun, two new levels.
- Four reusable Lua components, six enemy definitions opt in to impact handling. Core and host API unchanged. See PRE75_GAMEPLAY_PACK_3.md.

# pre74 — Usability & Menu Presentation

- Fixed viewport reflow on failed placement; stable card layout.
- Per-entity pointer hit radii, press-time input and configurable Choose/pause/result menus.
- Core simulation and Lua unchanged. See PRE74_USABILITY.md.

# 0.1.0-pre72 — Gameplay Pack 2

- Four new zombies: Buckethead, Brickhead, Runner, Berserker. Original bucket and brick PAM armor layers reused.
- Repeater and Twin Sunflower; reusable burst attack and health-triggered speed components, optional multi-object production and initial walk animation.
- Three new scenes (16, 23 and 42 enemies); original four scene files unchanged.
- Core and host API unchanged. New art is derivative/temporary. Lua mock tests and static validation passed; native Rust tests and gameplay pending. See PRE72_GAMEPLAY_PACK_2.md.

# 0.1.0-pre71 — Gameplay Pack 1

- Added Potato Mine, Cherry Bomb, Snow Pea, a status projectile and two explosion effects as project TOML/Lua content.
- Added reusable explosive, status-projectile and lifetime components and a marker-driven authored projectile option.
- Expanded Choose pools, preserved previous level schedules and added two new levels.
- Added temporary art, PAM clips, cards and a recolored Snow Pea atlas.
- Improved the Preview HUD, optional debug labels, temporary script-authored highlight and static texture scale.
- Simulation Core and Lua API unchanged. No new dependencies or save format changes.
- Lua mock checks and static content validation passed; Rust compilation and real gameplay tests pending.

# pre70 — Sky sun & Wall-nut

- pre69: reusable health-driven appearance component, three temporary Wall-nut sprite states and inventory icon.
- pre70: deterministic periodic sky collectible spawning from the scene grid, falling and landing, existing click collection and expiry; invisible logic entity with optional presentation flag. Both playtest levels updated without changing enemy waves, plant costs or damage.
- Three Rust integration tests added (not executed); Lua 5.4 syntax and mocked behavior checks passed. Original Modern Day background still not bundled. See PRE69_70_SKY_WALLNUT.md.

# pre68 — Field layout

- Independent background world bounds and optional grid guide visibility; old scene defaults preserved.
- Interactive grid calibration and local background import in Scene settings. Fit art around the grid or resize the grid itself.
- Four regression tests authored, not run. Modern Day asset download failed; existing game assets and levels untouched. See PRE68_FIELD_LAYOUT.md.

# pre67 — Sunflower presentation

- Temporary two-layer sunflower art, idle and production PAM-compatible clips, matching inventory icon. Original art not available.
- Optional production animation through existing Lua API; no balance or Core logic changes.
- One new integration test, not executed. See PRE67_SUNFLOWER.md.

# pre66 — Inventory appearance & projectile graphics

- Configurable inventory and Choose card presentation; scene TOML and visual form, shared card renderer, asset selection and cooldown indicator.
- Independent projectile visual radius and texture; reused existing pea sprite and Peashooter reference frame for the card. Both PvZ playtest scenes updated; no simulation changes.
- Four headless regression tests added (not executed). See PRE65_66_INVENTORY_PRESENTATION.md.

# pre64 — Collectibles & lane defense tools

- pre63: generic deferred Lua spawn, target-side interaction hook, click picking, separate expiring resource collectible and Sunflower production component.
- pre64: one-use Lua lane sweeper, optional inventory shovel and scrollable card row; two updated playtest scenes and geometric placeholder sprites.
- Five Rust integration tests added; Lua 5.4 mock tests passed. Rust build and UI verification pending. See PRE63_64_PLAYTEST_TOOLS.md.

# pre62 — PvZ playtest

- pre61: three generic world-aware scene rule conditions, evaluated through Game at the existing tick boundary.
- pre62: standalone `projects/pvz_playtest`, two levels, five entity definitions, reusable armor appearance component, read-only Lua armor data, pending spawns HUD. Existing projects preserved.
- Six headless regression tests added; see TEST_REPORT_PRE62.md for verification. No new dependencies or original Sunflower/sun/Wall-nut art.

# pre58 — Scene & Wave Editor

- pre57: editable scene settings, grid, background, initial resources, inventory/Choose, initial objects; draft validation through the real project runtime.
- pre58: wave/spawn schedule form; preserves existing scheduler and scene format. Five headless regression tests added, not executed here. See PRE57_SCENE_EDITOR.md, PRE58_WAVE_EDITOR.md and TEST_REPORT_PRE58.md.
- Existing gameplay, Lua, PAM assets and checkpoint format unchanged.

# pre56 — Animation Events & Combat Components

- pre55: route PAM frame markers and one-shot completion into Lua callbacks, expose logical animation-state commands and read-only object/target snapshots.
- pre56: reusable ranged, melee and death behaviors in Creator demo; no duplicate automatic weapon; terminal death then despawn. Existing original art unchanged. Sunflower and sun original assets are missing from the source package; not included.
- Four new headless Rust regression tests; Lua component logic checked using Lua 5.4 with mocked engine commands. Full compilation and GUI verification pending. See PRE55_ANIMATION_EVENTS.md, PRE56_COMBAT_COMPONENTS.md, TEST_REPORT_PRE56.md.

# pre54 — Asset Browser & Animation Editor

- pre53: project-local asset folder API, file import without replacement, folder creation, image thumbnails and full image inspection, relative path copy.
- pre54: independent PAM playback inspector with clips, frame stepping/scrubbing, speed/loop and display settings; explicit draft entity TOML update. Reuse catalog visibility, Core animation player and pre52 renderer.
- No dependency, authored game content, simulation or save-format changes. Five new test functions (one Unix-only). See TEST_REPORT_PRE54.md.

# pre52 — PAM Presentation & Preview Context

- pre51: optional project-local PAM catalog and atlas; automatic attachment on Core spawn; full affine textured mesh rendering in Creator Preview. Existing demo presentation updated without changing gameplay rules.
- pre52: isolated preview inherits entry-scene resources; asset TOML files can be edited in Creator. Five new headless regression tests.
- Checkpoint format and Cargo features unchanged. See TEST_REPORT_PRE52.md for static verification and outstanding runtime checks.

# pre50 — Creator & Preview

- pre49: optional desktop editor, Lua components, TOML entities/scenes, asset browser and console.
- pre50: separate Core preview, basic inventory/card editor and Choose, example project.
- Preserved legacy demo and checkpoint format. Compilation and execution pending local verification.

## 0.1.0-pre48 — Host API (combined pre47–pre48 release)

- Add recommended neutral `prelude`, host API revision and release constants; keep legacy imports and Cargo feature defaults.
- Add detached world and object inspection, sorted by public IDs, and expose diagnostic project stepping.
- Add CLI version and profile options, JSON report, and a PowerShell feature-matrix check script.
- Checkpoint v4 / Board Session v3 / project format v1 unchanged; no content modifications.

## 0.1.0-pre47 — Runtime profiling (included in pre48)

- Opt-in fixed-step wall-clock aggregates for core and seven subphases plus Lua dispatch; separate idle, fatal and quarantined fault counters.
- Preserve profiling enable flag and reset measurement window on successful staged replacement; no persistence in saves.
- Eight new test functions (seven integration, one unit). Rust execution status in test report.

## 0.1.0-pre46 — Optional TD toolkit (combined pre45–pre46 release)

- Move the unchanged animated lane-combat controller into `toolkits::td` behind a feature; preserve its legacy module path via re-export.
- Move the board adapter, legacy CLI, faction defaults, content, assets, scripts and rendering references into `projects/pvz_demo`.
- Preserve the legacy default feature and target names; provide a neutral build with no default features and update graphical resource roots.
- Keep universal scheduling and other neutral primitives in the runtime. No checkpoint format change. Module-level isolation, not a separate workspace.

## 0.1.0-pre45 — Project system (included in pre46)

- Add versioned `project.toml` manifest and transactional `ProjectRuntime` loader, fresh Game/Lua VM, explicit directed factions, definitions and optional entry scene.
- Add neutral CLI runner and an asset-free Lua counter project; use the PvZ manifest in the old graphical host.
- Six new integration test functions, one available only without the demo feature; no Rust execution in the editing environment.

## 0.1.0-pre44 — Shared combat tick (combined pre43–pre44 release)

- Run animated and normal attack strategies through a shared Game tick; resolve animation attacks before scene rules.
- Exclusive animation attack ownership, saved in checkpoint v4; prevent ordinary automatic weapons and bypassed ticks on owned actors.
- Keep unrelated animation events for their consumers; preserve PAM profiles and assets.
- Four new board regression tests, not executed. AnimatedBattle remains a distinct scheduling strategy.

## 0.1.0-pre43 — Unified scene runtime (included in pre44)

- Move board scene, economy, waves and catch-up time to Game; remove the battle's additional accumulator.
- Update board accessors and pause to take Game; update graphical demo and tests.
- Board session v3 contains no duplicate runtime; read old v1/v2 with consistent clocks and migrate attack ownership.
- The host adapter still owns project-specific rules and its animated battle state.

## 0.1.0-pre42 — Core audit (combined pre41–pre42 release)

- Add neutral and explicit-faction constructors; preserve legacy `Game::new` defaults.
- Reuse built-in target candidates in Rust/Lua filters; deterministic Rust predicate order.
- Iterative transform propagation with one adjacency build; allocation-free faction lookup.
- Preserve checkpoint v3. Document remaining architecture gaps; six new integration tests, not executed.

## 0.1.0-pre41 — Spatial broad phase (included in pre42)

- Transient sorted-interval AABB index for collision contacts, automatic weapon targeting and swept projectile hits.
- Preserve exact narrow phase, lane rules and ID order; conservative full-scan fallbacks.
- Three unit tests for sparse candidates and comparison with reference geometry, not executed.

## 0.1.0-pre40 — Persistent Lua state (combined pre39–pre40 release)

- World-owned scene/object JSON state, validated deferred writes and detached Lua reads.
- Checkpoint v3: persist state, interaction registrations and pending events; read v1/v2.
- Restore helper for rebinding registered behavior factories without synthetic spawn events; explicit limitations for VM state.
- Eight regression tests written, not executed (no Rust toolchain).

## 0.1.0-pre39 — Universal interactions (included in pre40)

- Named opt-in actions with enabled/range/lifecycle checks; one outcome event per request.
- Rust/Lua command queue integration and cleanup on death/despawn. Project code defines actual effects.

## 0.1.0-pre38 — Game-owned placement (combined pre37–pre38 release)

- Move the playable board's grid into Game; validate live public IDs and release footprints at death/despawn.
- Add six queued Rust/Lua placement operations and a detached Lua snapshot; optional authored scene layout/layers.
- Checkpoint and board session format v2, with v1 migration paths; no duplicated board occupancy.
- Update BoardLevel constructor to accept mutable Game. New tests written, not run.

## 0.1.0-pre37 — Entity lifecycle (included in pre38)

- Derived Active/Dead/Missing lifecycle view and sorted active object enumeration.
- Central death boundary for damage and HP-stat changes; one removal cleanup for world-owned runtime state.
- Stop autonomous movement/contact generation and Lua updates for dead actors, retain animations until project-controlled despawn.
- Add `on_death` to strict/resilient/diagnostic Lua behavior hooks; preserve deferred command and event semantics.
- Rust compilation and test execution pending (no Cargo/rustc).

## 0.1.0-pre36 — Session integration (combined pre35–pre36 release)

- Compose `Game`, board placement, board scene/waves and animated combat scheduler into a versioned board session.
- Rebuild placement indices through the existing validated API; check cross-system references before accepting the session.
- Sort animation domain events by public ID to make ordering independent of ECS layout.
- Add one board continuation regression test. Rust execution pending.

## 0.1.0-pre35 — Simulation checkpoints (included in pre36)

- Save/restore versioned JSON through `Game::save_checkpoint`, `Game::from_checkpoint` and `Game::restore_checkpoint`.
- Capture ECS components, scene/timer/resource state, wave progress, RNG and formula cache, live definition revisions, animation and contact state, event queues and public ID allocator.
- Recompile authored definitions and stage replacement; validate structural invariants. Reject unserializable Rust targeting closures.
- Add five checkpoint tests. Lua VM state and external controllers/resources are not serialized; see documentation. Cargo/rustc unavailable.

## 0.1.0-pre34 — Lua Scene API (combined pre33–pre34 release)

- Ten scene-scoped Lua commands, using the existing ordered Rust command queue and callback isolation.
- Detached scene snapshot (status, time, pending waves, flags, resources, timers) and three scene events.
- Explicit VM scene binding reset; pause/terminal state blocks scripted update ticks.
- Added eight scene tests and one board pause test; Cargo execution unavailable in the editing environment.

## 0.1.0-pre33 — Scene runtime and rules (included in pre34)

- Generic scene lifecycle, fixed-tick clock, pause/resume, victory/defeat and OR-of-AND declarative rule groups.
- Staged scene loading from TOML/typed data, initial objects, existing wave scheduler, shared resource and timer banks, restart with fresh IDs.
- Board example uses generic rules, time, resource and timer state; Space toggles pause.
- Existing content and combat mechanics retained. Full world serialization, Lua placement and deterministic replay remain future work.

## 0.1.0-pre32 — Paid abilities (combined pre31–pre32 release)

- Extend pre8 abilities with integer tick cooldowns, readiness, enable/disable, removal and atomic resource costs using pre29 ResourceBank.
- Add per-actor resource banks, public Rust methods and queued Rust/Lua mutation commands.
- Preserve legacy free-ability Game/GameApi interface and AbilityActivated event; low-level AbilitySlots interface changes.
- Add six integration tests. Compilation and execution pending (no Cargo/rustc).

## 0.1.0-pre31 — Collision & trigger API (included in pre32)

- Extend existing AABB contacts with mutual bit masks, stay events and directed sensor enter/stay/exit events.
- Add contact queries, explicit collider removal and deterministic exit events on despawn.
- Add Rust and Lua queue operations and Lua event payloads. Existing projectile collision pipeline unchanged.
- Add four integration tests. Compilation and execution pending (no Cargo/rustc).

## 0.1.0-pre30 — Universal placement

- Add optional headless GridLayout and PlacementGrid API: bounded geometry, named layers, rectangular footprints, blocked cells and atomic placement/relocation.
- Use the shared grid in BoardLevel; preserve existing TOML, planting API, combat, waves and economy. Release dead/despawned placements after combat and before planting.
- Add eight core placement tests and two board regression tests; Rust compilation and test execution pending (no Cargo/rustc).
- No changes to assets, Lua API, ECS transforms, colliders or gameplay definitions.

## 0.1.0-pre29 — Resources & Timers

- Add generic scoped integer ResourceBank and deterministic TimerBank Rust APIs.
- Migrate board sunlight balance, payment and passive income to shared modules; preserve TOML and public board API.
- Add six core integration tests and one board regression; compilation and runtime verification pending (no Cargo/rustc).
- No changes to assets, Lua API, existing combat timers or gameplay rules.

## 0.1.0-pre28 — Playable board

- Headless BoardLevel API: grid occupancy, sun economy, fixed-tick waves, victory/defeat.
- Use existing LevelTimeline and AnimatedBattle, add catalog aliases for Conehead.
- Default visual scene: playable 5x9 board, P under cursor, HUD, three waves; retain B/C/M debug modes.
- Add eight regression tests. No changes to original PAM or texture assets.
- Cargo and visual runtime verification pending.

## 0.1.0-pre27 — Multi-lane combat

- Generalize AnimatedDuel to AnimatedBattle with per-actor attack state and deterministic nearest-target selection.
- Optional logical lane ECS tag, snapshotted by projectiles; preserve free-form untagged shots.
- Keep old duel API and original graphics assets; add three-lane visual fixture on M.
- Render and update damage appearance independently for each actor.
- Add seven headless regression tests and PRE27_MULTI_LANE_COMBAT.md.
- Static and archive verification only; Cargo and graphical execution remain pending.

## 0.1.0-pre26 — Armor & Damage States

- Generic single-slot ECS armor, overflow damage, Lua commands and armor events.
- TOML-driven original cone damage stages and arm damage; hit tint.
- Original pea texture extracted from RSB metadata.
- Six integration tests; see PRE26_ARMOR_DAMAGE.md.

## 0.1.0-pre25 — Animation-driven attack and damage

- Add renderer-independent `AnimatedDuel` and validated TOML attack/hitbox profiles.
- Use original `use_action` for shots, configurable `bite` events for melee, actual ECS damage and death.
- Add offset AABBs for PAM-origin-aware projectile hits and contacts.
- Preserve explicit looping actions until gameplay releases them; clean controller on despawn.
- Add ten animated combat tests, one offset-hitbox test, and a checked headless example.
- Preserve original PAM/atlas assets and Conehead appearance. No armor durability or new sprite assets.
- Static checks and offline muzzle geometry passed. Cargo tests and visual runtime not executed here.

## 0.1.0-pre24.4 — PAM matrix and loop fix

- Correct binary affine coefficient order; regenerate both original PAM JSON files.
- Named loops wrap at authored stop markers; one-shots still stop.
- Add six regression tests and offline reference previews of normal and cone walk.
- Cargo / Bevy runtime verification pending.

## 0.1.0-pre24.3 — Bevy 0.20 compatibility hotfix

- Use `bevy::ui_widgets::Button` and `Added<bevy::ui::Pressed>` instead of deprecated UI aliases.
- Explicitly enable the optional Bevy UI widgets feature for graphics.
- Use `FontSize::Px` for the button label.
- Bind mutable Mesh and ColorMaterial asset guards as `mut`.
- Preserve pre24.2 affine renderer, muzzle socket and Conehead visual profile unchanged.
- Cargo build and runtime checks remain pending; source and archive checks only.

## 0.1.0-pre24.1 — PAM appearance / terminal states / affine signs

- Fixed binary PAM frame-change affine 16.16 conversion (formerly wrong 20x scaling); re-decoded original PvZ2 animations.
- Added per-instance hidden nested-sprite profiles, configured by TOML.
- Corrected normal Peashooter / unarmored zombie appearance in combat example.
- Terminal death animation holds the last frame.
- Signed scale in the Bevy example preserves reflections; shear diagnostics.
- Added seven integration tests against original PAM files and two offline reference frames.
- No changes to gameplay damage or projectile sockets. Full Rust build pending Windows validation.

## 0.1.0-pre23.1 — hotfix
- Исправлено E0499 при обновлении пути движения (`src/core.rs`).

## 0.1.0-pre23
- Logical animation state controller for all entity types.
- Declarative TOML state-to-clip mapping, ECS movement-driven walk/idle, one-shot actions.
- Synthetic zombie PAM test asset, Bevy visual fixture, headless tests.
- Real Browncoat PAM/atlas still not provided.

## 0.1.0-pre22 — Generic PAM Animation Catalog
- TOML animation catalog with secure project-relative loading and cached PAM assets.
- Generic attach/spawn for any entity definition; headless demonstration and tests.
- Fixed clip loop start; inherited nested sprite additive blending.
- Native PAM binary and atlas identity not yet supported.

## pre21 — Lua diagnostic runtime

- New opt-in `step_scripted_diagnostic()` and `dispatch_script_events_diagnostic()`.
- Isolated global `engine.on` failures; failed subscriptions replaced with inert callbacks.
- Per-instance project factory failures are reported without blocking other objects.
- Per-callback GameApi command rollback; existing strict/resilient modes unchanged.
- Four integration tests and `PRE21_LUA_DIAGNOSTICS.md`.
- Cargo compile/tests not executed in the build container.

## pre19 — Project-aware Lua Loader

- TOML `script` field and project-local Lua factories, one behavior instance per spawned object.
- Automatic spawn binding through existing lifecycle dispatcher; explicit manual bindings retain priority.
- Root-bound file loading and integration regression tests.
- New project script example and `PRE19_PROJECT_LUA.md`.

# 0.1.0-pre18 — Lua entity lifecycle (VelesTDstudio)

- Added `engine.bind_behavior(id, {on_spawn, on_update, on_despawn})` and `engine.unbind_behavior(id)` using Lua callback tables.
- Added `LuaRuntime::dispatch_entity_behaviors` to execute ordered lifecycle hooks via validated read-only context tables.
- Added `Game::step_scripted`, `dispatch_script_events`, and `advance_seconds_scripted`, using the existing deferred `GameApi` command queue.
- Existing global events and previous `step` APIs remain available.
- Added six lifecycle regression tests, a standalone `lua_lifecycle_demo`, and `PRE18_LUA_BEHAVIORS.md`.
- Formatting/parser checks performed; full Cargo/Bevy compilation unavailable in this preparation environment.

# 0.1.0-pre17 — Lua Movement and Trajectory Bridge

- Added Lua path commands `engine.set_path` and `engine.clear_path` using the pre16 waypoint system.
- Added `engine.set_projectile_sine` and `engine.clear_projectile_trajectory` for existing projectile IDs.
- Extended shared `GameCommand` and `GameApi`; Lua keeps using queued commands and never borrows ECS.
- Added four tests and `lua_path_demo` example; see `PRE17_LUA_MOVEMENT.md`.
- Full Cargo tests and Windows graphics run not verified in this environment.

# 0.1.0-pre16 — Routes and Curved Projectiles

- Added generic waypoint path follower, Rust Game API commands, and deterministic fixed-tick movement integration.
- Added optional sinusoidal projectile trajectory with existing swept collision logic; straight shots are unchanged.
- Added route/projectile tests and a standalone headless example.
- No project-specific game mechanics or editor changes. Full Cargo build remains unverified here.

# 0.1.0-pre15 — Lua auto-target filters

- Automatic weapons now respect named Lua predicates during `Game::step_with_lua`.
- `GameApi` and Lua command queue expose predicate registration and clearing.
- Existing geometry, faction and health filters still run before custom scripts, selection remains stable.
- Added `advance_seconds_with_lua`, example and five regression tests.
- A missing Lua runtime produces an explicit error; ordinary `step()` remains compatible.
- Verification: rustfmt syntax validation and ZIP integrity; full Cargo build unavailable in packaging environment.

# VelesTDstudio 0.1.0-pre14 — Composable Targeting Runtime

- Added `src/targeting.rs`: independent geometric detection, health/faction filters, target selection, deterministic tie-breaking.
- Built-in detection shapes: all, circle, forward line/strip, axis-aligned rectangle, sector.
- Added `Game::query_targets`, `query_targets_with`, `query_targets_sorted_by`, `configure_targeting`, `remove_targeting`, `targeting_profile`.
- Added per-owner registered Rust predicate for automatic targeting (without changing geometry or other weapon logic).
- Added queued Rust API commands and Lua `configure_targeting` / `remove_targeting`; named read-only Lua target predicate bridge.
- Optional TOML `[targeting]` profile on definitions; automatic attacks honor it, otherwise retain old `weapon.range` circle behavior.
- Added generic asset-free line-turret example and targeting integration tests; no special PvZ entity classes introduced.
- Full Cargo/Bevy build not verified on this host (missing local dependency toolchain); Windows validation required.

# 0.1.0-pre13 — OBB importer + anchored projectile preview

- Added `src/obb.rs`: scan/import of user-provided Android `.obb` files, safe path handling, curated extraction and JSON import manifest output.
- Added headless CLI commands `cargo run -- --scan-obb ...` and `cargo run -- --import-obb ... [output_dir]`.
- Added `Game::fire_projectile_from(...)` so gameplay projectiles can be spawned from an explicit world-space muzzle point instead of only the owner root.
- `visual_demo`: hides `custom_*` and `gatlingpea_*` overlay resources by default, reducing false costume/variant parts in the base Peashooter preview.
- `visual_demo`: manual `S` fire now derives a projectile spawn anchor from PAM mouth/spit parts when available, addressing the pea appearing too high above the muzzle.
- Added OBB importer tests for archive scan, extraction and path sanitisation.
- See `PRE13_IMPORTER.md` for scope and remaining limits.
- **Verification limitation:** full Cargo/Bevy build and Windows run were not executed in this environment.

# 0.1.0-pre12 — Animation Control + Manual Fire

- Extended the dependency-free `AnimationPlayer` with pause/resume and validated playback speed.
- Added `Game::pause_animation`, `Game::set_animation_speed`, and `Game::animation_state`.
- `visual_demo`: S starts the Peashooter's one-shot `attack` clip. Only its PAM `use_action` frame creates a real ECS projectile. At animation completion, playback returns to `idle`.
- The projectile is rendered as a small green debug marker, with position taken from the same ECS game world as damage/collision.
- P pauses/resumes, +/- changes playback speed, and R resets idle. Existing T/C/G and Escape keys stay intact.
- Added 4 headless integration tests for clip pause/speed, PAM event count, projectile damage, and Game controls.
- Reused pre11.1 art, atlas mappings, renderer and core simulation; no changes to assets or their matching.
- **Verification limitation:** Full Cargo/Bevy build and tests were not run in this environment. Windows validation is required.

# 0.1.0-pre11.1 — PAM geometry / outfit correction

- `AtlasRegion.logical_size`: preserves original PAM image dimensions separately from atlas crop pixels.
- Added the affine-aware top-left → Bevy sprite-center conversion (`image_center_transform`).
- Visual preview hides `custom_*` costume images by default; **C** toggles all costumes for diagnosis.
- **G** toggles corrected/legacy sprite size and anchor to compare alignment. **T** still switches textures/debug markers.
- Extended offline atlas generator to write logical sizes; added geometry and outfit tests.
- Original PAM-to-atlas ID matching remains inferred and full Bevy compilation is unverified in this environment.

# 0.1.0-pre10.1 — Graphics Compile Hotfix

- Fixed Bevy 0.20 `insert_non_send` API call in `visual_demo`.
- Fixed E0502 by cloning a resolved atlas region before mutating the texture cache.
- Full Bevy build remains to be verified on Windows.

# 0.1.0-pre10 — Graphics Preview

- Optional full Bevy 0.20 graphics feature with a separate `visual_demo` window.
- Verified-manifest Atlas Resolver + PAM part interpolation and colored debug fallback.
- ECS simulation bridged to Bevy render update, window/camera/lawn, moving zombie placeholder.
- Headless graphics data preflight and additional tests.
- Fixed inner archive path `pvz2_engine/`.
- See `PRE10_GRAPHICS.md` for setup and limitations.
- Graphics feature NOT yet compiled with Cargo in this environment.

# 0.1.0-pre9 — Periodic Status Runtime (2026-11-18)

- Added `src/status.rs`: fixed-tick periodic damage, independent named effects, refresh, expiration and explicit removal.
- Integrated `StatusEffects` component with `Game` spawn, fixed-tick scheduler, typed damage/resistance and faction restrictions.
- Added optional source attribution and defined source-despawn persistence semantics.
- Added four status events and Lua event payloads; exposed matching queued Rust/Lua commands.
- Added `tests/status.rs` (7 integration tests), `examples/status_demo.rs`, and `PRE9_STATUSES.md`.
- Kept existing speed effect handling intact; this does not replace or silently change movement modifiers.
- Verification: Rust formatting and Cargo metadata succeeded; **full Cargo test not run** (offline Bevy dependencies unavailable).

# 0.1.0-pre8 — Event Bridge / Ability Runtime (2026-11-18)

- Добавлены Lua-подписки `engine.on(event_name, callback)` на 12 событий ECS, включая боевые.
- Добавлен однократный безопасный раунд `Game::dispatch_lua_events`: Lua получает снимок событий, команды применяются после всех подписчиков, новые события ожидают следующего раунда.
- Добавлен ECS-компонент `AbilitySlots`: произвольные именованные способности с кулдаунами по фиксированным тикам.
- Расширен единый `GameApi` и Lua API командами `configure_ability` / `activate_ability`.
- Событие `AbilityActivated` позволяет задавать спецэффект через Lua без жёсткой логики в Rust.
- Добавлены 5 интеграционных тестов `tests/abilities_events.rs`, `examples/ability_demo.rs`, документация `PRE8_EVENTS_ABILITIES.md`.
- Полная Bevy/Lua сборка здесь **не проверена**; требуется запуск `cargo test` на ПК пользователя.

# 0.1.0-pre7 — Combat Runtime (2026-11-18)

- Добавлены ECS-компоненты `Weapon`, `Projectile`, таймер автоматической атаки и универсальное создание снаряда.
- Реализована проверка пройденного пути снаряда против хитбоксов без пропуска быстрых попаданий.
- Добавлена интеграция с Faction Relations, сопротивлениями, здоровьем и событиями.
- Добавлены направленные события `AttackFired`, `ProjectileHit`, `ProjectileExpired`.
- Настройка оружия через TOML `[weapon]`, Rust GameApi и команды Lua.
- Добавлены `tests/combat.rs`, `examples/combat_demo.rs`, диагностика боя в обычном `cargo run`.
- Уточнена обработка урона для сущностей без компонента Health (ошибка вместо паники).
- Ограничения и статус проверки: `PRE7_COMBAT.md`.

# Changelog

## 0.1.0-pre1 — initial source milestone

### Added
- Rust Cargo source project pinned to Bevy ECS 0.20 and mlua 0.12.
- DefinitionRegistry: parse/validate TOML, reject duplicate object IDs, numeric runtime keys.
- ECS components: Identity, Health, Attack, Velocity, WorldPosition.
- Shared Rust command API and Lua command adapter with controlled application.
- 30/60 fixed simulation ticks for headless movement.
- GridGeometry conversion and nearest cell resolution.
- Six tests (4 core + 2 scripting), sample definitions and script.

### Verification
- TOML parsing verified.
- Cargo compilation and tests: NOT RUN (toolchain absent).

### Not implemented
- Formula DSL, `match` Lua dialect, multi-VM, content hot reload, animations, graphics, gameplay, mod packaging.

## 0.1.0-pre2 — Formula Compiler (2026-11-16)

### Добавлено
- `src/formula.rs`: независимый компилятор выражений и вычислитель на Rust.
- Математические операции `+ - * / **`, скобки, унарные операторы, переменные.
- Функции `sqrt`, `cbrt`, `log`, `sin`, `cos`, `abs`, `floor`, `ceil`, `min`, `max`.
- Случайные выражения `rand(int, a, b)` (границы включены), `rand(float, a, b)`.
- Воспроизводимый RNG SplitMix64, передаваемый явно в контекст вычисления.
- Статический сбор зависимостей формул и отметка наличия рандома.
- Обработка ошибок синтаксиса, неизвестных переменных и недопустимых математических значений.
- Шесть изолированных unit-тестов для Formula Compiler.

### Реализация
- Исходное выражение разбирается однократно в дерево операций (Pratt parser).
- Исполнение использует подготовленное дерево, без повторного разбора строки.
- Модуль не требует внешних crates и компилируется отдельно через rustc.

### Проверка
- `rustc 1.100.0 --test src/formula.rs`: **6/6 passed**.
- Полная сборка Cargo с Bevy и mlua **не проверена**: crates отсутствуют в офлайн-среде.

### Пока не реализовано
- Связывание `[formulas]` и `[rules]` с TOML-загрузчиком и ECS.
- Зависимости между несколькими формулами, кеширование `on_spawn/on_event/on_change`.
- Компиляция в байткод и оптимизация общего графа выражений.
- Hot reload для формул.

## 0.1.0-pre3 (source-only, uncompiled)

- Integrated pre2 expression compiler into TOML definition preparation.
- Added formula cache policies and per-entity seeded runtime state.
- Added typed damage, percent resistances/vulnerability, multiplicative speed effects, and level/mint commands.
- Extended public Rust/Lua command APIs to use the same domain commands.
- Added safe definition replacement without automatic migration of spawned objects.
- Added example TOML, Lua, and implementation notes in `PRE3_ARCHITECTURE.md`.
- **Build and tests not run:** Bevy/mlua dependencies unavailable in the environment.
- Added a TOML level wave compiler and fixed-tick spawn scheduler (`levels.rs`), with a sample handcrafted level.

## 0.1.0-pre4 — Animation foundation (2026-11-17)

- Added a reusable Rust animation core independent of graphics, Lua and Bevy.
- Added import of decoded PAM JSON with image IDs, sprite layers, nested sprites, keyframes and events.
- Added Bevy ECS animation component, draw-list adapter, and event queue.
- Exposed animation playback through the common domain-command API for Rust and Lua.
- Bundled a real Peashooter PAM JSON and a headless usage example.
- Standalone animation runtime tests: 4 passed / 4 total with Rust 1.100.0.
- **Unverified**: full Cargo build (Bevy/mlua dependencies unavailable); no on-screen rendering yet.

## 0.1.0-pre5 — Foundation (source release, 2026-11-18)

- Added `foundation.rs`: LocalTransform composition, parent links, child deletion policies,
  movement direction and acceleration, collider geometry, factions, directed interaction
  matrix and typed gameplay events.
- Extended `Game` with entity hierarchy (`spawn_child`, `set_parent`, `children`, `despawn`),
  transform propagation and cycle protection; world/grid coordinate semantics retained.
- Replaced hardcoded `pos.x -= speed * dt` movement with direction-based fixed-tick movement;
  added speed effects and an optional acceleration component.
- Added deterministic AABB overlap enter/exit events (baseline O(n²) broad phase).
- Added configurable directed faction relationships, faction-aware damage with explicit
  attackers, nearest-target queries, and TOML `faction` field (defaults to `neutral`).
- Added gameplay event drain, tick counter, fixed-step wall-clock accumulator and
  interpolation fraction. Rendering and Lua remain outside the simulation step.
- Exposed foundation commands through the shared `GameApi` queue and Lua frontend.
- Added `tests/foundation.rs`, `PRE5_FOUNDATION.md` and `scripts/pre5_demo.lua`.

**Verification:** All edited Rust files pass `rustfmt` parsing and formatting.
Full `cargo test` was not possible here because crates.io DNS resolution failed and
`bevy_ecs` / `mlua` are not cached; Bevy integration remains unverified.

## 0.1.0-pre6 — Explicit startup diagnostics (2026-11-18)

- Replaced silent successful demo exit with `TEST SUCCESS` / `TEST FAILED` summary.
- Per-stage diagnostics for TOML loading, ECS entity creation, Lua execution,
  Rust/Lua commands, combat state, formula-derived attack update, fixed ticks and movement.
- Explicit nonzero exit code for invalid arguments, resource failures, and failed checks.
- `cargo run` now defaults to bundled sample definitions if no paths are supplied.
- Added `diagnostics.rs` with four standalone tests and `PRE6_DIAGNOSTICS.md`.
- Stable archive root folder: `pvz2_engine/` (no version suffix).
- Standalone diagnostics tests: **4/4 passed** with Rust 1.100.0.
- Full Cargo integration still untested here because Bevy is absent from the Cargo cache.

## 0.1.0-pre11 — Atlas research and first experimental textured PAM preview (2026-11-18)

- Included original extracted 768 and 1536 Peashooter PNG atlas pages.
- Detected 37 pixel-grounded alpha regions in each PNG, corresponding in count to the 37 PAM image references.
- Added **tentative** one-to-one IDs by global size matching and cross-resolution image-shape matching; saved the full 37-entry candidate manifest, numbered preview and CSV audit.
- The Bevy visual demo now shows tentative textured parts by default; **T** toggles back to debugging tiles.
- Offline atlas coverage and rectangle-geometry tests added.
- Original source-packing metadata, image margins and affine-shear-perfect rendering remain unsolved. No Bevy/Cargo integration build was run here.

## 0.1.0-pre24.2 — True Affine PAM Geometry / Attachments / Conehead Button

- `visual::pam_affine_quad`: four exact affine-transformed vertices per PAM image,
  including nested transform, shear and reflected winding; atlas UVs normalized
  against loaded texture dimensions. `original_pam_combat` now renders Mesh2d
  geometry rather than approximate Sprite rotation + scale decomposition.
- Reuse mesh/material assets per stable PAM layer. Reclaim assets when layers are
  hidden, clips change, or the scene restarts; prevent unbounded GPU asset growth.
- Draw lists now carry nested sprite names, allowing a data-driven `PamAttachment`
  and `AttachmentRegistry`. `peashooter_mouth` provides the real-frame `muzzle`
  position for projectile spawn in `content/animations/original_attachments.toml`.
- Original combat example has a clickable `Restart: Conehead [C]` button, C for
  restart with original cone slot, B for normal, R for current variant.
- New integration tests in `tests/pam_affine_socket_cone.rs`.
- Limitation: the graphical example still uses one untextured green circle for
  pea projectiles; atlas sprites retain normal alpha blending, but additive PAM
  layers do not yet use an independent additive material pipeline.

# pre60 — Entity & Component Editor
- pre59: entity draft form; component attachment, typed parameters, inventory and visual settings; reusable animation profiles; demo collider component.
- pre60: Lua/TOML highlighting, non-executing syntax validation, parameter hints, searchable Lua API signatures. Five headless tests added. See PRE59_ENTITY_EDITOR.md and PRE60_COMPONENT_EDITOR.md.

## pre80 — Elemental Gameplay Pack
- Added six electric/fire plants, Fila-mint and Pepper-mint, original PAM assets and two playtest scenes.
- Added reusable projectile, attack, Torchwood and homing cloud components; extended existing optional projectile/mint behavior.
- Used original first-level and mint records from RSB. No simulation Core/API or Preview changes.
- Lua tests and asset validation passed; native compilation not run. See `PRE80_ELEMENTAL_PACK.md` for limitations.

## pre92 Stage 2 — Native Project Package API
- Native VPROJ v1 pack, inspect, verify and unpack; SHA-256 and bounded ZIP extraction.
- Creator import/export/verify windows, file picker, asynchronous progress and opening the extracted project. Export saves modified tabs; open forms must be applied or closed.
- Headless `veles-package` CLI and regression tests including a Python-generated fixture.
- Existing game files and standalone VPAK compiler unchanged. Rust compilation and GUI testing pending on developer PC.

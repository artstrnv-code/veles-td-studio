# pre25 — Animation-driven attack and damage

Based on pre24.4, whose real PAM rendering and walking were confirmed by the user on Windows. The original binary PAM, decoded JSON, atlas images, affine renderer, socket definitions and cone appearance are unchanged.

## Scope and architecture

`src/animated_combat.rs` provides `AnimatedDuel::new`, `step`, `advance`, `request_shot` and `defeat_melee`. This is a reusable renderer-independent single-lane, two-actor combat adapter (ranged actor faces right; melee actor approaches from the right). It uses ordinary `ObjectId` handles, the existing `Game` simulation, `Game::fire_projectile_from`, `Game::damage_from`, faction rules, projectile collision, and animation events. It does not implement a second health model. The host owns the target IDs and delegates its fixed simulation ticks to the adapter. The visual example and the headless example use the same code.

`content/animated_duel.toml` configures attack range, lane tolerance, initial delay, fire interval, clip and event labels, socket, projectile speed/radius/lifetime, damage type, bite reach, death state and per-actor hitboxes. Actor health and damage remain in existing definition TOML (plant 300 HP / 20 damage, zombie 190 HP / 10 damage). Values are prototype parameters, not verified original PvZ2 balance.

- A ranged attack starts only against a living hostile actor in the same lane. The projectile is emitted on original PAM `use_action` (absolute frame 47), from the current muzzle socket. It damages the first valid actor hit by the existing swept collision logic. It is not applied instantly when the attack animation begins. No additional projectile is emitted after the intended target dies during wind-up.
- The melee actor stops within configured reach and holds the looping logical `attack` state. The original `eat` clip has no authored gameplay commands, so `AnimationCatalog` supports optional TOML `frame_events` to add markers without editing binary or decoded PAM files. Eight provisional `bite` markers at frames 189, 216, 243, 270, 297, 324, 351, 378 are within the original clip (153–411 inclusive). They are editable timing choices, not verified original damage frame locations.
- Every bite marker checks living source/target, faction and range again and uses the normal directed damage API. A dead plant is removed (this Peashooter PAM has no death clip), and the zombie resumes walking if movement is enabled. A dead zombie stops attacking and moving, plays `death`, and is removed after the terminal frame has completed and the next tick starts.
- `Game::set_collider_offset` adds an optional world-axis AABB offset, defaulting to zero for existing objects. Used by swept projectiles and collision contacts. The zombie's PAM visual origin is far from its torso; the configured box is centered at (190,160) relative to that origin and spans y=60..260. Offline reference evaluation of the original frame 47 gives the muzzle offset (273.1267, 161.4115), inside the vertical hitbox. The box is a configurable approximation, not a pixel-perfect hit mask.
- Explicit looping non-motion animation states no longer get overwritten by the automatic idle/walk resolver. Returning to idle/walk releases that state. Despawning now cleans up the animation controller; clearing a movement path no longer accidentally removes it.

## Run and check

```powershell
cargo test --test animated_combat
cargo test --test combat
cargo run --example animated_combat_demo
cargo run --features graphics --example original_pam_combat
```

The headless demo prints `TEST SUCCESS` only after both outcomes have been checked. In the visual demo: S manual shot, Space toggles automatic fire (an already-started shot may finish), W toggles movement (contact attacks remain enabled), C or the existing button restarts with cone, B with normal zombie, R restarts the current appearance, D debug-inflicts fatal damage using GameApi, Esc exits. A is no longer needed: eating starts automatically on contact. Console logs include actual damage, remaining HP, projectile hits and deaths.

Test with auto fire enabled to defeat the zombie. Restart and disable auto fire before a shot is launched to observe the zombie eat the plant and continue walking. With prototype stats, a complete plant consumption takes about 30 bites, so it is intentionally not instant.

## Tests and limitations

New tests cover a single original muzzle event, swept offset collision, movement stopping, repeated eat markers, death/removal and walking resumption, friendly-fire rules, other-lane rejection, deterministic tick batching, invalid markers and debug death during eating. These Rust tests are added but not executed in this environment: Cargo/rustc are unavailable. TOML/JSON parsing and offline evaluation of the muzzle/hitbox/marker data were executed successfully.

The adapter is a first single-pair combat integration, not a multi-lane target selection or full PvZ2 simulation. It assumes the attack PAM advances at most one frame per game tick for exact socket sampling (30 fps source and 30 Hz simulation in this demo); higher-rate animation requires event-frame pose snapshots. It owns the animation event queue; direct integration with Lua dispatch and general multi-object targeting is still pending. Existing Lua and GameApi damage paths remain unchanged. Conehead is visual only: no armor durability, damage stages or original pea texture is introduced in this release. No changes to animation matrix decoding.

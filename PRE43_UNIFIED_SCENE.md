# pre43 — Game-owned board scene

The board now installs its validated SceneRuntime and LevelTimeline in Game. BoardLevel retains only authored project configuration and its participant IDs. Scene status, resources, flags, timer events, wave cursor and catch-up time are owned by Game. BoardLevel and AnimatedBattle both use the Game catch-up clock. The project's wave actors are initialized in the before-simulation hook; economy and terminal rules are handled after the tick's animation phase. First wave spawn at t=0 is still deferred to the first board tick, preserving board behavior.

## API changes

- `BoardLevel::sun/status/pending/elapsed_seconds(&Game)` read the authoritative Game state.
- `BoardLevel::set_paused(&mut Game, bool) -> Result<(), GameError>` routes through SceneCommand; external scene pause and credit commands use the same state.
- `BoardLevel::new` requires an empty, unticked default Game with no timeline/grid. The renderer's existing restart builds a fresh Game.
- Adapter-required worlds reject direct `Game::step` and `step_with_lua` while running, instead of silently skipping the adapter. The board must be driven by `BoardLevel::step/advance` with its battle and assets. Replacing the scene with a normal authored scene requires replacing the old board adapter too.

## Saves

Board session v3 removes the duplicated scene, wave timeline, grid and accumulator from the board object. Game checkpoint v4 records adapter ownership and animated attack ownership. Old board sessions v1/v2 are read by moving their existing scene, wave timeline and backlog into Game, provided their clock counters agree. v1 grid migration is retained. Legacy core v1–v3 checkpoints without the new fields remain readable by default. Standalone Game checkpoint alone does not restore host-owned battle state; use BoardLevel::restore_session for a full board. The old standalone AnimatedBattle accumulator is no longer used; legacy board sessions use their own board accumulator.

## Limits

This is not a full transaction over a tick: an asset/setup error in the adapter can leave a partially processed tick; stop and recreate/restore the session after such an error. The project adapter currently has no combined scripted-Lua step driver or authored generic restart source. Existing SceneCommand and Lua command types have not been changed.

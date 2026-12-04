# pre36 — Board session integration and ordering

The playable board in pre34 stores independent scene runtime, occupancy and waves outside `Game`; the animated battle controller also holds per-actor attack state. Saving only `Game` therefore cannot resume the board. The project adapter now composes all three states without moving PvZ-specific rules into the engine checkpoint.

```rust
let json = level.save_session(&game, &battle)?;
let (new_game, new_level, new_battle) = BoardLevel::restore_session(&json)?;
// Replace the three objects as one session after success.
(game, level, battle) = (new_game, new_level, new_battle);
```

The board session format version 1 contains an engine checkpoint string, board configuration, board scene state, income timer, wave cursor, accumulator, placement layout/layers/blocked cells/footprints, enemy list and animated battle configuration, attack cooldowns, targets and death/shot progress. Placement's redundant cell index is reconstructed through validated placement operations, not deserialized as a second authority. Restored battle registrations are validated but not replayed, avoiding reset of combat timing. Save at a completed tick or successful placement; stale board/battle references (for example, host despawn just before cleanup) are rejected until cleanup. External asset catalog, appearance profile, atlas and socket registry remain the caller's responsibility; keep the same project resources. Max session length: 256 MiB. No save menu or hotkeys added; use the Rust API.

The animation ECS adapter sorts emitted signals by public ObjectId (stable within each actor). This removes dependence on storage/archetype iteration order across restore. Existing movement, combat, contact and status systems already sort their externally visible events. Full deterministic replay has not been proved by execution.

The two scene runtimes remain separate, and generic placement still remains a toolkit rather than a Game-owned registry. General Lua placement, script-owned state persistence and a unified scene/board lifecycle remain follow-up integration work.

## Local verification

```powershell
cargo test --test checkpoints
cargo test --test board_level
cargo test
cargo run --features graphics --example original_pam_combat
```

The new board regression compares continuation of the original and restored session with real PAM assets. No compiler or Cargo is available in the editing environment, so all Rust execution is pending. Existing game content and controls are unchanged.

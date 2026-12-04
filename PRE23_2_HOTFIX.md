# pre23.2 — zombie visual compile hotfix

Corrects the two errors reported by Windows Cargo for `examples/zombie_pam_visual.rs`:

1. `App::insert_non_send_resource` is replaced with the Bevy 0.20 method `App::insert_non_send` (E0599).
2. The walking direction is calculated before calling `scene.game.set_direction`, avoiding simultaneous mutable and immutable borrows of `scene` (E0502).

Retains the previous `pre23.1` E0499 fix in `src/core.rs`.

Check locally:

```powershell
cargo run --features graphics --example zombie_pam_visual
cargo test
```

The fix has been inspected and packed, but cargo compilation was not available in the archive-building environment.

# PvZ2 Engine 0.1.0-pre10.1 — graphics compile hotfix

Windows Bevy 0.20 compilation errors reported in `examples/visual_demo.rs`:

1. `App::insert_non_send_resource` was an invalid method. Replaced it with `App::insert_non_send`.
2. The atlas resolver held an immutable borrow of `scene` while its texture cache was modified (E0502). The region is now cloned before updating the cache; this releases the borrow.

No gameplay or rendering behavior is intentionally changed. The original debug fallback remains intact.

Run:

```powershell
cargo run --features graphics --example visual_demo
cargo test
```

**Verification:** source and archive integrity inspected here. Full Bevy graphics compilation has **not** been executed in this environment; it must be checked on Windows.

The inner archive directory remains `pvz2_engine/`.

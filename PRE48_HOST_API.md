# pre48 — recommended host API

The `pvz2_engine::prelude` module re-exports project-neutral types for tools and hosts.
Existing imports and feature defaults are preserved. `HOST_API_VERSION = 1` identifies
this initial recommended surface, separate from `ENGINE_RELEASE`, manifest and save formats.
The project is still pre-release; no general semver guarantee is made.

```rust
use pvz2_engine::prelude::*;
let mut runtime = ProjectRuntime::load("projects/neutral_demo")?;
runtime.game.set_profiling(true);
runtime.step()?;
let scene = runtime.snapshot();
let objects = runtime.game.object_snapshots();
let report = runtime.game.profile_report();
```

`Game::runtime_snapshot()` is an owned aggregate including clocks, status, entity counts,
resources, timer count, placement count and pending queue lengths. Collider counts include
components on dead entities if present; active counts include non-health projectiles.
`Game::object_snapshot(id)` returns None for missing IDs; `object_snapshots()` includes all
existing IDs (including dead entities and projectiles) in ascending public ID order.
Snapshots are explicit O(N) aggregate inspection / O(N log N) object list operations;
not automatically copied each tick, not commands, not restoration formats. No events drained.
`ProjectRuntime::step_diagnostic()` exposes existing callback quarantine, while `step()`
remains strict. `--version` provides the release identifier; Cargo package name/version stay unchanged.

## Boundaries and remaining work

- Checkpoint v4, Board Session v3 and project manifest v1 are unchanged.
- Existing Rust and Lua functions are retained. No actual Creator UI or new gameplay is added.
- Historical public low-level modules remain accessible; full API privacy/semver migration is deferred.
- The animated TD host still has its own scheduling strategy. Lua VM continuations remain unsaved.
- Core feature matrix and graphics must compile and pass tests before declaring a stable engine.

Run `tools/check_core.ps1` from PowerShell or its four Cargo commands manually. See
`TEST_REPORT_PRE48.md` for actual verification status.

# pre45 — Project system (included in pre46)

A project directory has a `project.toml` manifest. The project API constructs an independent `Game` and `LuaRuntime` and reuses the existing definition, script and scene loaders. No new simulation system or ECS model is introduced.

```toml
format = 1
id = "my_game"
name = "My game"
tick_hz = 60
definitions = ["content/actor.toml"]
entry_scene = "scenes/start.toml"

[[factions]]
attacker = "blue"
target = "red"
allowed = true
```

`format` is the manifest format, not the Checkpoint version. Directed faction rules default to no permission; there are no implicit PvZ relations in ProjectRuntime, even with the legacy feature enabled. An entry scene is optional for projects that provide a custom host. A headless CLI run with `--ticks` greater than zero requires an entry scene.

```rust
use pvz2_engine::project::ProjectRuntime;

let mut project = ProjectRuntime::load("projects/neutral_demo")?;
project.step()?;
let save = project.game.save_checkpoint()?;
// A reload stages a new game and Lua VM; this discards progress on success.
project.reload()?;
# Ok::<(), pvz2_engine::GameError>(())
```

All listed definitions, their optional Lua factories and the entry scene must resolve inside the canonical project root. The existing project file checks reject absolute paths, traversal and escaping symlinks; text input is capped at 1 MiB per file. Duplicate paths, duplicate directed faction entries, unsupported manifest versions and invalid tick frequencies are rejected. Definitions are registered before scene instantiation. An error during load/reload does not replace the live project. Factories must return a Lua function and may not enqueue Game API commands during definition load. This is validation, not an untrusted-code sandbox; only load scripts you trust.

`ProjectRuntime::step()` executes the existing scripted fixed tick. Checkpoint format v4 remains unchanged. Project reload starts a new authored session, not a checkpoint resume; for checkpoint resume the caller must still rebind Lua factories using the existing API.

The new neutral demonstration uses no external graphics or PvZ-specific code. It updates one persistent Lua counter in a neutral scene.

```powershell
cargo run --no-default-features -- --project projects/neutral_demo --ticks 30
cargo test --no-default-features --test project_runtime
```

Six integration test functions (including one neutral-build-only test) have been written. Rust compilation and execution are unverified.

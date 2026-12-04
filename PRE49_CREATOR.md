# pre49 — Creator Foundation

Run on Windows from the Cargo project root:

```powershell
cargo run --no-default-features --features creator --bin veles-creator
```

To open an existing project folder:

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- projects/creator_demo
```

The desktop editor uses optional eframe/egui 0.31.1. It is a separate host, not a dependency of the headless Core. Existing Bevy/PAM demonstration remains available via `cargo run --features graphics --example original_pam_combat`.

## Authoring

The project folder contains `project.toml`, `components/`, `entities/`, `scenes/`, `assets/`. Open an existing folder by typing its path and pressing Open. Create Component, Create Entity and Create Scene generate non-overwriting files and open them in tabs. Save / Ctrl+S writes the active tab. Revert discards unsaved edits. Refresh rescans the project. The bottom panel lists assets and shows editor/process messages. Unsaved changes block project switching and launching preview. The primary English UI strings are in `src/bin/creator/strings.rs`; remaining labels are in the UI source.

### Components

A Lua component is a reusable factory: `return function(id, params) return { on_spawn = ..., on_update = ..., on_death = ..., on_despawn = ... } end`. It uses the existing `engine.*` API. The Lua runtime composes the callbacks in alphabetical order of component keys. Each entity instance receives a fresh params table. State keys are shared within one entity; use distinct keys in different components. Factories should not issue queued commands before lifecycle callbacks. A failed component callback is a failure of the combined entity behavior. This version does not introduce Lua ECS component storage.

### Entities

```toml
[metadata]
id = "producer"
name = "Producer"
inventory = true

[stats]
hp = 100.0

[components.income]
amount = 25
resource = "sun"
interval_ticks = 90

[inventory]
cost = 50
resource = "sun"
cooldown = 3.0
```

`[components.income]` resolves to `components/income.lua`; optional `script = "components/other.lua"` overrides the path. Other existing core definition fields such as `faction`, `weapon`, `targeting`, `formulas` remain available. New entities have no standalone Lua script. Legacy definitions listed in the manifest remain compatible. `entities/*.toml` are discovered automatically and should not also be listed in `definitions`. IDs must be unique. Optional `[visual] texture = "assets/textures/producer.png"` points to a PNG or JPEG for basic preview.

### Scenes

Metadata `id`, `name`, `type` (`scene`, `level`, `map`) is separate from Core's existing scene source fields. See `projects/creator_demo/scenes/first_level.toml` for the full grid, waves, resources and rules. All three types currently use the same runtime; the type is authoring metadata. No campaigns, worlds or locations. `project.toml` can be edited to set the entry scene.

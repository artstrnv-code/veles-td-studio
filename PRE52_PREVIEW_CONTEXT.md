# pre52 — Isolated preview context and authoring

Component and entity Preview remain isolated, but inherit the resource definitions and starting balances of the manifest's `entry_scene`. They do not inherit its actors, waves, timers, grid, inventory, background or win/loss rules. The entry scene itself is never modified. The same helper is used for `ProjectRuntime::preview_component` and `ProjectRuntime::preview_entity`.

This fixes the reported `invalid command: unknown resource: sun` from `components/income.lua` in the bundled demo. Expected: 300 sun initially; after 90 simulation ticks at 30 Hz, 325 sun. The component-only preview still uses its default Lua parameters; arbitrary required custom parameters and undeclared resources are not invented by the host. A project without an entry scene has no inherited resources. For those cases author a test entity/scene.

Assets panel now opens TOML files, including the animation catalog and atlas manifest, in the same text editor. Save changes and press Preview or Restart / reload to use the updated data. The previous external-process architecture remains unchanged; no hot reload or visual animation editor added.

## Run

```powershell
cargo run --no-default-features --features creator --bin veles-creator
```

Open `entities/shooter.toml` and click Preview to inspect the animated plant. Open `scenes/first_level.toml`, click Preview, select Producer and Shooter, then Start. Select Shooter and click a grid cell. Walker spawns after five seconds. Open `components/income.lua` and Preview to check resource income independently.

## Local verification

```powershell
cargo test --no-default-features --test creator_presentation
cargo test --no-default-features --test creator
cargo check --no-default-features --features creator --bin veles-creator
cargo test
```

The Rust compiler and Cargo are unavailable in the release-generation environment. These tests are authored, not executed; GUI behavior and Windows compilation require local confirmation. See TEST_REPORT_PRE52.md.

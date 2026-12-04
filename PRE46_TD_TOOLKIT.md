# pre46 — optional TD toolkit and legacy project separation

The lane-based animated combat controller is in `src/toolkits/td/animated_combat.rs` and is compiled only with `td-toolkit`. Public imports are available as `pvz2_engine::toolkits::td::AnimatedBattle`; the historical `pvz2_engine::animated_combat::*` path remains a compatibility re-export under that feature.

The PvZ-specific board adapter, its manifest, definition TOMLs, scripts, atlases, animation source and converted data, and reference images are in `projects/pvz_demo/`. The graphical example now loads its initial definitions and faction rules from that project's manifest. Atlas loading uses the new project asset root. Existing test/example target names remain stable; the legacy targets requiring PvZ fixtures or compatibility semantics are enabled by `pvz-demo`. Generic core/scene/spatial/resource/placement/Lua tests remain available in neutral builds. Existing tools referencing the resource tree use its new path. Historical documentation predating this release may still refer to the old root paths.

Feature matrix:

| Feature set | Meaning |
|---|---|
| `--no-default-features` | Neutral engine, generic project loader and headless CLI; no TD animation controller or PvZ board |
| `--no-default-features --features td-toolkit` | Neutral engine plus reusable animated lane combat |
| default (`pvz-demo`) | Historical development/test compatibility, enables `td-toolkit` and the board adapter |
| `graphics` | Optional Bevy graphics, independent of the `pvz-demo` feature |

```powershell
cargo check --no-default-features
cargo check --no-default-features --features td-toolkit
cargo test --no-default-features
cargo test
cargo run --features graphics --example original_pam_combat
```

The historical `Game::new()` defaults are available only when the `pvz-demo` feature is selected. Without it, `Game::new()` is neutral; `Game::new_neutral()` and `ProjectRuntime` remain neutral in every build. The old `cargo run` smoke test is enabled only with `pvz-demo`. Its optional explicit TOML arguments now use paths under `projects/pvz_demo/`. The neutral CLI runs the generic manifest loader and keeps the OBB commands.

Universal spawning, waves (`LevelTimeline`), placement, combat primitives and scene APIs remain in the core because they are already generic. No change to attack timing, balance or Checkpoint/Board Session versions was intended. BoardLevel still uses private crate APIs and the specialized animation host; this is feature/module isolation within one crate, not a separate Cargo workspace or a generic plugin ABI. PvZ is a custom Rust-host project, not a fully declarative Lua game; its old host still does not integrate scripted ticks. The full development archive retains the user's original imported resource files for regression tests; they are not required by the neutral build and must not be distributed without appropriate rights.

Static verification: archive integrity, manifest parsing, literal Rust include paths, project-local data references, identical relocated resources and unchanged animated controller source. Cargo/rustc unavailable: no actual compile, test execution or rendering verification. A neutral build with `projects/pvz_demo` physically removed remains a required runtime verification.

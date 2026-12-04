# pre58 test report

Base: pre56 source ZIP. Five headless regression tests added in
`tests/creator_scene_editor.rs`: round-trip and rules preservation, wave
validation, invalid grid/inventory, legacy and optional fields, project
resources/background validation.

## Run locally

```powershell
cargo test --no-default-features --test creator_scene_editor
cargo test --no-default-features --test creator_combat_components
cargo check --no-default-features --features creator --bin veles-creator
cargo run --no-default-features --features creator --bin veles-creator
```

Open `first_level.toml`, edit initial sun to 450 and wave count to 5,
Validate / Apply / Save / Preview. Check Choose and placement as before.

Cargo and rustc were not found in the build environment. Rust compilation,
new test execution, and graphical launch are not verified. No benchmark claims.

Static package comparison: 256 original files byte-identical, 8 changed, 6 new, 0 removed. All 32 TOML files parse with Python tomllib.

# pre60 test report

Base: pre58 SCENE_WAVE_EDITOR source archive, 270 files.
- Parsed all 32 TOML files with Python tomllib.
- Compiled all 14 Lua files in text mode with system Lua 5.4 (no execution).
- Parsed 21 parameter declarations; checked all demo component paths.
- Executed a small Lua smoke test using a mocked engine: collider defaults,
  explicit half extents/sensor, and walk direction. Passed. This is not an ECS test.
- Compared all 67 Lua reference signatures' names to the Rust registration sites.
- Compared the source tree to pre58; all unchanged files and all asset bytes match.
- Added five Rust integration tests, not executed: Cargo/rustc are not installed.
- Desktop compilation, graphical operation, runtime compatibility of aliases and
  the complete regression suite remain to be verified on a Rust workstation.

Suggested commands:

```powershell
cargo test --no-default-features --test creator_entity_editor
cargo test --no-default-features --test creator
cargo test --no-default-features --test creator_combat_components
cargo check --no-default-features --features creator --bin veles-creator
cargo run --no-default-features --features creator --bin veles-creator
```

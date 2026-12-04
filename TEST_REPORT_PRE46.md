# pre46 validation report

Executed static checks against pre44 and the extracted pre46 tree:
- 42 relocated resource files compared byte-for-byte with pre44; all identical.
- Relocated `board_level.rs` and `animated_combat.rs` compared byte-for-byte with pre44; both identical.
- 134 literal Rust `include_str!` / `include_bytes!` paths resolved.
- Both project manifests parsed; definition, script and entry scene paths resolved.
- All existing animation catalog PAM paths and both atlas manifest texture paths resolved.
- Cargo.toml parsed and every explicitly declared test/example target file exists.
- New integration test source contains six tests, one conditional on a neutral build.

Not executed: cargo check/build/test, CLI execution, graphical demo, performance tests, or the compile check with the legacy project physically removed. Neither Cargo nor rustc is available on the editing machine. Static checks do not prove Rust type correctness or runtime behavior.

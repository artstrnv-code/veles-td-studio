# 0.1.0-pre6 — Headless startup diagnostics

## Usage

From the `pvz2_engine` directory:

```powershell
cargo run
cargo run -- content/peashooter.toml content/browncoat.toml
cargo test
```

`cargo run` performs a **demo self-test** (not the complete automated test suite).
It loads the two sample definitions, creates entities, executes the existing Lua
script, applies Rust and Lua gameplay commands, checks HP/attack results and
runs 30 fixed simulation ticks. Each successful check prints `OK`; a failure
prints `FAILED` with its cause.

The run always prints a summary containing `TEST SUCCESS` or `TEST FAILED`,
`Passed` and `Failed` counts. Success returns process exit code 0. A missing
file, invalid TOML, invalid arguments, script error, unexpected gameplay result
or simulation error produces a nonzero exit code and a failure summary.

The self-test is intentionally defined around the bundled demo content and
`scripts/demo.lua`: alternate input files must define `base:peashooter` and
`base:browncoat`, while the demonstration script must still set attack to 24
and cause 20 damage. The CLI is not a generic level runner yet.

`cargo test` is separate and covers the full set of Rust tests, including
`tests/foundation.rs` and standalone diagnostics tests. **Do not interpret
`TEST SUCCESS` as proof that the full test suite has passed.**

## Implementation

- `src/diagnostics.rs`: `CheckReport` and `verify`; independent of all external crates.
- `src/main.rs`: explicit stages and error propagation; summary after early failure.
- `src/lib.rs`: exports the diagnostics module.
- Archive's stable root folder is **`pvz2_engine/`** for convenient extraction.

## Verification

- `rustc 1.100.0 --test src/diagnostics.rs`: 4/4 tests passed.
- Modified Rust files formatted with rustfmt 1.100.0.
- Full `cargo test` / `cargo run` not run here: `bevy_ecs` is missing from local
  Cargo cache. Run both on your Windows PC and report errors if any.

**Important when updating over an existing folder:** extracting a ZIP does not
remove old files. The versioned outer ZIP file is new; the internal root folder
remains `pvz2_engine` for all future releases.

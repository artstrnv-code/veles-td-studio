# Verification — pre48

Base: `VelesTDstudio_0.1.0-pre46_PROJECT_TD_TOOLKIT_SOURCE.zip` (209 files).

Performed in the editing environment:
- Extracted pre46 and compared source paths and SHA-256 hashes against the new tree.
- Verified all 200 unchanged files match the base. No removed files. Nine modified files,
  eight additions including this report (217 files). All project content/assets unchanged.
- Parsed Cargo.toml and both project manifests using Python tomllib.
- Checked the new module paths, public exports and instrumentation call sites by source inspection.
- ZIP CRC and final archive round-trip comparison performed by packaging script.

Not performed:
- `cargo test --no-default-features --test host_api` attempted: command not found (127).
- `rustc`, `cargo` and PowerShell are absent from PATH. No Rust compilation, test execution,
  feature-matrix validation, graphical run or timing benchmark has been performed.
- Eight new test functions are present (seven integration, one unit); none executed.

To verify on a development machine, from project root:

```powershell
cargo test --no-default-features --test host_api
.\tools\check_core.ps1
cargo run --no-default-features -- --project projects/neutral_demo --ticks 300 --profile-json
```

The four feature-matrix commands are in the script. A successful check is necessary before
calling this a stable build. No claim of measured performance or full compatibility is made.

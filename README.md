# Veles TD Studio

A data-driven 2D tower defense engine and authoring toolkit written in Rust, with Lua 5.4 scripting, TOML project data, PAM animation playback, visual editors, campaign navigation and portable game export.

## Quick start

Install Rust/Cargo and a platform C/C++ toolchain (MSVC on Windows). From the engine directory:

```powershell
cargo run --release --no-default-features --features creator --bin veles-creator
```

The default project is `projects/neutral_demo`, a minimal asset-free runtime example. Use the project field or Import Project to open an external authored project. For the neutral campaign:

```powershell
cargo run --release --no-default-features --features creator --bin veles-creator -- --campaign projects/neutral_demo
```

Headless runtime:

```powershell
cargo run --no-default-features -- --project projects/neutral_demo --ticks 30
```

## Project packages and builds

VPROJ is an editable ZIP container with a versioned manifest and SHA-256 checksums. VPAK contains runtime assets and compiled Lua. Exported Windows games use an executable plus `game.vpak`.

```powershell
cargo run --no-default-features --bin veles-package -- pack projects/neutral_demo neutral.vproj
cargo run --no-default-features --bin veles-package -- verify neutral.vproj
cargo run --no-default-features --bin veles-package -- unpack neutral.vproj imported_neutral
cargo run --release --no-default-features --bin veles-build -- projects/neutral_demo builds/neutral Neutral.exe
```

The output directory must not exist. Current standalone exports require a campaign manifest; single-scene exports remain planned.

## Architecture

- `src/`: fixed-tick runtime, ECS, Lua API, project and campaign data, render layers and UI models.
- `src/bin/creator/`: desktop editor and preview.
- `src/bin/game/`: standalone game host.
- `src/bin/build/`, `src/bin/package/`: command-line build and package tools.
- `projects/neutral_demo/`: minimal redistributable fixture.
- `tests/`: engine regression tests and optional local game integration suites.

## Verification

```powershell
cargo test --no-default-features
cargo check --no-default-features --features creator --bin veles-creator
cargo check --no-default-features --features runtime --bin veles-game
```

Optional historical suites require their local fixtures: `pvz-demo` (legacy Rust demo and examples), `pvz-playtest-tests` (external playtest at `projects/pvz_playtest`), and `creator-demo-tests` (old creator example). These fixtures are not distributed in the public engine repository. Do not use `--all-features` on a clean checkout without them. The public defaults are independent of those optional features.

The engine and external game projects have separate licensing. See the repository LICENSE. No license grant for third-party game assets is implied.

Status: pre92 repository cleanup. Native compilation of this cleanup still needs confirmation on a clean checkout. See CHANGELOG.md.

# pre91 — Project Compiler & Standalone Runtime

Windows x64 portable export. Open the project in Creator, save all tabs, apply/close editor forms, click **Build Project**, choose engine source folder, new output folder outside project and EXE filename, then click Build Project again. Build runs on a worker thread. Cargo output is shown after the compiler exits. Rust/Cargo and the native build toolchain are required on the developer machine.

CLI equivalent (from engine source):

```powershell
cargo run --release --no-default-features --bin veles-build -- projects/pvz_playtest builds/pvz2 PvZ2.exe
```

Distribute both `PvZ2.exe` and `game.vpak`. The game loads the package next to its EXE, extracts it into a fresh temporary directory, launches the existing campaign host, and cleans temporary data on normal exit. Progress stays in `saves/` alongside the executable. The folder must be writable. No editor windows are linked into the standalone host. Shared project parser, gameplay preview renderer and engine APIs remain shared. No Rust source, authoring reference directory or raw source_pam directory is exported.

VPAK is a ZIP-based container. Collection is conservative (all runtime assets/entities/scenes/components, plus explicitly declared paths), not reachability pruning. Lua .lua entries are replaced with stripped Lua 5.4 bytecode under their original path; runtime loaders accept byte slices. Export validates the original and then extracted project with the real runtime before Cargo compilation. Package extraction rejects traversal, duplicate paths and excessive file sizes. Only use trusted packages; bytecode is neither encryption nor a safe untrusted mod format. No virtual random-access filesystem or single EXE mode yet. Normal exit cleans temporary resources; forced termination can leave temporary files. No signing, installer, runtime DLL audit, cross-compilation or separate build metadata/version UI in this release.

Native checks to run:

```powershell
cargo test --no-default-features --test pre91_build
cargo check --no-default-features --features creator --bin veles-creator
cargo check --no-default-features --features runtime --bin veles-game
```

Native compilation and Windows launch have not been verified in the authoring environment (Rust toolchain absent). Do not distribute as a tested Windows release until an exported game has been launched on a clean PC.

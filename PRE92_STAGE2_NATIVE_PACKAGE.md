# pre92 Stage 2 — Native VPROJ

Install over pre92 Stage 1 by extracting the patch at the parent of `pvz2_engine`. The Python reference tools remain optional. No Python is needed for native operations. Cargo may download the new dependencies `sha2`, `semver`, `unicode-casefold` and optional Creator file dialog `rfd`.

## Creator
Run `cargo run --release --no-default-features --features creator --bin veles-creator`.
- Import Project: select a VPROJ, choose a **new** destination folder with existing parent, click Import Project. On success the extracted project opens. The archive's `manifest.toml` is metadata only, not extracted into the editable project.
- Export Project: apply or close forms; modified source tabs are saved. Choose a new `.vproj` file outside the project. Export validates the resulting package; no source script is executed.
- Verify Package: select an archive and validate every listed file without extraction.
- The Project folder field or a positional command-line argument may also point to a `.vproj` to open the import dialog.
- Build Project remains the existing standalone compiler. Packaging a scene-only project works, but standalone compilation still requires a campaign in this release.

## CLI (no editor)
```
cargo run --release --no-default-features --bin veles-package -- pack projects/pvz_playtest PvZ2.pvz.vproj
cargo run --release --no-default-features --bin veles-package -- info PvZ2.pvz.vproj
cargo run --release --no-default-features --bin veles-package -- verify PvZ2.pvz.vproj
cargo run --release --no-default-features --bin veles-package -- unpack PvZ2.pvz.vproj D:/VelesProjects/pvz_playtest
cargo test --no-default-features --test pre92_package
```
The output must not already exist. `info` checks archive structure and metadata, not every digest. `verify` checks all digests. The Stage 1 manifest's 0.1.0-alpha.1 minimum engine version is treated as the VPROJ compatibility baseline (not a claim that Alpha 1 has shipped). Higher minimum versions are rejected. No authentication or trust guarantee is provided by SHA-256: only unpack trusted projects for execution. Do not edit extraction directories concurrently with import. No game assets are redistributed in this patch.

## Validation performed in authoring environment
- Python reference tests 8/8 passed.
- Python verifier confirmed all 625 file records in the actual existing PvZ2.pvz.vproj.
- Python-generated 3-file fixture added for native cross-format testing.
- Six Rust integration tests authored; Rust compiler unavailable here, so native build, cross-language roundtrip and GUI behavior remain unverified. The native implementation and changes are provided as source, not a compiled executable.

# pre62 verification

Performed in this environment:
- All 22 Lua files parsed using system Lua 5.4 (text chunks, without executing their factories for the syntax check).
- Armor behavior executed on Lua 5.4 against a mocked deferred Engine API; initial equip, intact/damaged/critical appearance, and removal at zero durability passed. This is not a Rust or graphics test.
- All 42 TOML files parsed with Python tomllib. Checked new project entity/component paths, animation profiles/PAM JSON, scheduled entity references, lane centers, card references, and wave counts (6 and 10).
- 272 of 279 pre60 files are byte-identical, including all previous projects. Existing graphics copied into the new project unchanged except catalog metadata.
- Rust compiler and Cargo are not installed in this environment. Six new integration test functions are authored in tests/pvz_playtest.rs, but not compiled or executed. Actual level completion, balance and cone visual correctness require local playtesting.

Commands for Windows:

```powershell
cargo test --no-default-features --test pvz_playtest
cargo test
cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest
```

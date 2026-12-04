# VelesTDstudio 0.1.0-pre64 — Full Source Build

This is a complete source archive. It already includes the pre63–pre64 changes.
You do NOT need to download or apply a separate patch, and you do NOT need a pre62 archive.

## Install

1. Extract the `pvz2_engine` folder from this archive to a location such as `D:\`.
2. Open PowerShell in `D:\pvz2_engine`.
3. Run:

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest
```

This opens the Creator with the `projects/pvz_playtest` project loaded.

## Included pre63–pre64 changes

- Collectible sun entities and resource collection interaction.
- Sunflower production through reusable Lua components.
- Lane lawnmowers implemented as reusable components.
- Shovel selection and plant removal from the board.
- `engine.spawn()` and interaction hooks required by these mechanics.
- Updated PvZ playtest scenes and entities.

## Notes

- This archive contains source code, assets, project files and tests; it is not a precompiled Windows executable.
- The sun and lawnmower currently use placeholder textures. Original Sunflower, Sun and Lawnmower assets were not present in the source assets used for this release.
- Build and graphical runtime validation must be performed on a machine with the Rust toolchain installed.

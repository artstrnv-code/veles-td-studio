# pre73 — Original PAM & Modern Day

Source: the seven user-provided RSB v4 byte chunks, in order xaa through xag.
Combined length 930,496,512 bytes. The RSB group table fits the supplied parts.
Original binary PAMs for new visual profiles are retained in
`projects/pvz_playtest/source_pam/`. Decoded JSON and PNG atlases are used at runtime.

- Sunflower, Twin Sunflower, Wall-nut, Potato Mine, Cherry Bomb, Snow Pea, Repeater:
  original PAM and resource-manifest atlas rectangles. Inventory cards are crops
  rendered from original PAM poses, not the original seed-packet UI art.
- Original Sun, Modern mower, mine explosion and Cherry Bomb top explosion.
  The Cherry Bomb rear effect is not composed in this version. Existing gameplay
  durations remain unchanged; full original effect clips may therefore be truncated.
- Wall-nut Plant Food armor and costume layers are hidden in normal play.
- Modern Day background is composited from four original front-lawn atlas regions,
  cropped to the gameplay viewport and visually aligned to the existing 9x5 grid.
  All seven levels keep their original logical coordinates, waves, and economy.
- Regular pea texture is extracted from IMAGE_PROJECTILEPEA. Ice projectile texture
  remains the pre72 asset. Runner and Berserker retain the original shared zombie art.
- All Lua files and Rust files except the release identifier are byte-identical
  to pre72. Non-visual entity and level settings compare equal to pre72.

## Offline import tooling

`tools/rsb_extract/rsb_v4_extract.py` extracts individual groups from ordered split
parts; `rton_manifest.py` decodes the resource manifest; `pam_convert.py` decodes
PAM v6 with extended packed layer flags; `etc1_decode.c` decodes the ETC1+A8 texture
format used by the imported atlases. The Python tools run outside the game.
For PAM field layout reference: https://github.com/LambdaEd1th/pam-codec

## Validation

11 newly imported binary PAM files fully decoded; 13 animation catalog entries,
387 atlas regions and 63 TOML files checked. All timeline layer references,
resource IDs, state labels and the Snow Pea/Repeater attack markers checked.
Offline renders of representative original poses inspected. No Rust compilation
or interactive gameplay test was performed in the build environment.

Launch from the source root:

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest
```

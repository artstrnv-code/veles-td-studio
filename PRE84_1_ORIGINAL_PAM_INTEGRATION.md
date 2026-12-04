# pre84.1 — Original PAM Integration

Base: pre84 Special Zombie Pack. This is a presentation-focused intermediate release, not a new gameplay pack.

## Imported original resources

The seven supplied byte-ordered RSB v4 chunks were read directly with `tools/rsb_extract/rsb_v4_extract.py`. The original PAM files are preserved in `projects/pvz_playtest/source_pam/`. The decoded PAM v6 JSON is consumed by the existing Rust PAM Runtime. The original ETC1+A8 texture payloads were decoded to RGBA PNG with the existing offline decoder. Source atlas regions are from the RSB's resource manifest; the selected original manifest groups are preserved in `projects/pvz_playtest/reference/pre84_1_rsb_manifest.json`.

- 11 character PAMs: Disco-tron 3000, its disco jetpack dancer, Bug Zombie and the Lost City basic passenger, ZCorp Consultant, ZCorp HelpDesk (ground and suspended), Chicken Wrangler and chicken, Weasel Hoarder and weasel, Hypno-shroom.
- 5 additional effect PAMs: Hypno effect, chicken shock, Consultant effect, HelpDesk laptop projectile and laptop explosion. These are imported and validated but are **not spawned by gameplay yet**.
- 10 new 1536-density atlases; 666 new exact PAM-image regions, including the effect assets.
- 17 animation catalog profiles replaced, including hypnotized variants and the suspended HelpDesk.
- Hypno-shroom inventory icon rendered from its original PAM and atlas (not a recovered original seed-packet texture).

## Presentation integration

Logical idle, movement/flight, attack and death states use original labels. Additional dance, throw, release, takeoff and landing clips are available through the animation profiles for subsequent action synchronization. The falling HelpDesk uses `hang_idle` while the existing world-space descent runs, avoiding double vertical motion. The base Disco damage overlays and the passenger's unused armor layers are disabled in the initial profile. The new character sizes/origins were estimated from original art and the current 64-unit board; interactive adjustment may still be necessary.

`special_zombie.lua` supports an optional `hide_after_release` list. Chicken Wrangler and HelpDesk remove their carried chickens and laptop, respectively, through the existing sprite-visibility API when the already implemented release action fires. `hypno_bait.lua` supports optional Plant Food intro and looping powered presentation states. These hooks do not change the release conditions, damage values, resource cost, faction conversion or other ability rules.

The original placeholder attack clips had project-authored bite markers. The new markers and per-state playback speeds preserve their **mean** number of bites per second, not identical individual bite timestamps or original-game attack timing. HP, damage, movement speed, spawn counts, cooldown parameters and the 24 existing level files are unchanged. No Rust runtime implementation changes; only the stale `ENGINE_RELEASE` identifier is synchronized to pre84.1.

## Verification

- All 12 Lua 5.4 regression suites passed using a mocked Engine API, including visual-release hooks and Hypno-shroom Plant Food playback. All project component Lua files compile in Lua 5.4.
- `python tools/check_pre84_1_graphics.py` validates the new 17 profiles, all 16 original PAMs against their binary sources, image IDs, frame references, hidden layer names, active bite-marker ranges, atlas bounds, and all project TOML files.
- `python tools/check_pre84_1_graphics.py --preview reference.png` renders 12 representative original character frames in an independent Pillow renderer. This is not a game screenshot.
- All 24 prior scene files verified byte-for-byte against pre84. All previous entity stats and faction assignments unchanged.
- Native Rust compilation, GUI execution, interactive combat and actual sound synchronization were **not** performed: no Rust toolchain in the build environment.

## Remaining work

The full dance/throw/tree/knockback action sequences are not yet synchronized with the pre84 gameplay timers. Imported special effects are available but not yet played by the simulation. The original damage-stage transitions for Disco-tron, the weasel tree/release sequence, the exact chicken running/bite cycle, a natural empty-hand HelpDesk walk after throwing, and exact original attack frame synchronization remain for future work. Runtime checks are especially needed for airborne positioning, the initial/terminal frames of short clips, Plant Food and actor facing after hypnosis. No new gameplay entities or levels were added.

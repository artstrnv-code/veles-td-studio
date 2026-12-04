# pre86 — Primal Defense Pack

Base: pre85 Jurassic Marsh & Hypno Bugfix. The chosen scope completes the basic Jurassic plant family and adds matching ground zombies before campaign work.

## Content

- Primal Peashooter: 175 sun; fires a 50-damage rock at a 2-second interval, 50% deterministic pseudo-random chance of a 64-unit push and 0.5-second stun on eligible ground attackers. Plant Food launches five rocks. The existing Torchwood conversion is retained as a project-specific choice.
- Primal Sunflower: 75 sun; produces three 25-sun collectibles every 240 ticks (8 seconds at 30 Hz), with nine on Plant Food.
- Primal Wall-nut: 75 sun, 900 HP, 5-second cooldown, 80% crush resistance (three 1500-damage smash hits without armor), 1600 Plant Food armor. Existing health appearance and mint behavior reused.
- Primal Potato Mine: 50 sun, 5-second arming, 1800 damage in a 192x192-unit rectangular envelope; Plant Food arms it and creates two already-armed Primal clones in free cells, not ordinary mines. Existing mint modifiers remain available.
- Jurassic Browncoat, Conehead and Buckethead reuse the existing walker and armor rules and original Jurassic basic PAM. Flags and alternate armor are hidden by default; armor component reveals the correct stage. Pterodactyl can carry these variants.
- Level 29 (Primal Defense) and level 30 (Jurassic Counterattack) use the existing modern-day board, fixed test inventory, standard win/loss conditions and all four new plants.

## Implementation

No new native gameplay logic. `elemental_projectile.lua` adds optional impact_distance, impact_stun and impact_percent fields; only targets opting in to impact receiving and not airborne or carried qualify. `plant_food.lua` adds optional clone_definition with the historical default unchanged. Existing TOML resistance, animation, mint, armor, grid claim and revival systems are reused. The only previous entity definition changed is dino_pterodactyl (extended carry allowlist). Old 28 scene files remain byte-identical. Rust release string updated only.

Original resources: 8 PAMs, 6 ETC1+A8 textures decoded to PNG, 233 new atlas regions. Original binaries and manifest subset kept under source_pam and reference. Four card icons generated from the original rendered frames. Independent renderer preview is not a screenshot of the game.

## Verification

14 Lua 5.4 mock suites, all 53 component syntax checks, pre84.1/pre85/pre86 asset and configuration validators. New tests cover opt-in knockback, airborne/carried exclusions, sun animation marker, duplicate events, distinct clone definitions, and blast boundaries. The original first 28 scene files and 143 of 144 existing entity TOMLs are byte-identical; only pterodactyl allowlist differs.

Run `cargo test --test pre86_primal` and `cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest` on the development PC. Open scenes 29 and 30.

## Limitations

Rust toolchain absent here; native compilation, native test and GUI gameplay were not executed. Exact original timings, balance, sizes, visual anchors and animation transitions are provisional. Rock knockback uses existing waypoint behavior and may affect large opt-in ground zombies. Mine radius is a rectangular approximation. Sun production uses several normal sun pickups instead of a dedicated large one. Plant Food clips use existing timed behavior rather than all original clip phases. Jurassic zombies share existing basic stats, not a full original roster. No new Jurassic background, audio, campaign, skull/brick variants, Trog or Jurassic Gargantuar. Existing pre85 known limitations and unconfirmed Hypno reproduction remain.

# pre79 — Animation Timing & Visual Polish

Base: pre78 HOTFIX. No new gameplay content. Original PAM/atlas assets, levels, plant stats, resource value, collisions and combat rules are preserved.

## Changes

- `animation.state_speeds` in the animation catalog is an optional map from logical states to positive finite playback speed multipliers. Profiles without a map retain the existing manual speed API. Configured profiles default unspecified states to 1.0. The original 30 FPS and fixed simulation rate are not changed. Fifteen catalog profiles use a trial idle rate of 0.9; the shared zombie profile also uses walk=0.9. Action clips stay at 1.0.
- Starting a clip refreshes its draw list immediately, so the previous pose does not persist until the next tick.
- Creator Preview has a `Smooth visuals` toggle (on by default). Interpolates positions and compatible PAM layers between adjacent simulation snapshots; no interpolation across state changes, topology changes, backwards frame jumps or skipped ticks for PAM layers. This is render-only. It introduces up to one simulation tick of display latency and does not change hit testing or simulation. No crossfades between unrelated clips.
- `sun` and `sky_sun`: scale 0.20 -> 0.52; click radius 25 -> 52 world units. Reward/lifetime unchanged.
- Optional `produce_object.marker` synchronizes regular Sunflower and Twin Sunflower resource spawning with the original `use_action` signal (29 and 14 frames after production clip start, respectively). Unanimated producers retain instant production. Normal production interval remains configured in ticks, but first payout occurs later by the marker delay. An interrupted clip does not issue a delayed sun.
- `family_attack.marker_only` enabled for Moonflower, Nightshade, Dusk Lobber, Grimrose and Shadow Peashooter ordinary attacks that have verified PAM action events. Timer-only swallow and other unsupported event cases retain previous fallback. Plant Food timing is not globally reworked.
- Removed three unused crate-private functions and one unused UI string; gated legacy TD adapter-only methods behind `td-toolkit`, and narrowly suppressed unused TickPhase fields when that adapter is disabled. No changes to combat or tick frequency.

## How to verify

```powershell
cargo run --no-default-features --features creator --bin veles-creator -- projects/pvz_playtest
cargo test --no-default-features --features creator --test animation_timing_pre79 --test pvz_playtest --test creator_menu_input
```

Try Level 09 and Level 10. Compare Smooth visuals on/off, collect falling and produced suns, watch Sunflower and Nightshade trigger at action poses. Test pause/resume, restart and planting during cooldown. Optional `idle` and `walk` multipliers can be adjusted in `projects/pvz_playtest/assets/animations/catalog.toml`.

Validation performed: Lua 5.4 syntax for 57 files and eight mocked API check scripts; all 109 TOML parsed; original marker locations checked in the PAM JSON; ZIP integrity and file comparison. Native Rust compiler/GUI unavailable in authoring environment; Rust integration test added, not run. The 0.9 animation rate is an experimental visual choice, not a verified original game setting. Exact original transitions, Plant Food timing, balance and rendering latency need real playtesting.

# pre56 — Combat components

The Creator demo uses reusable `ranged_attack.lua`, `melee_attack.lua`, and `death.lua` components. No per-plant or per-zombie behavior is implemented in Rust. Existing TD Toolkit and legacy demo remain unchanged.

- Shooter uses the configured forward line targeting profile. Its automatic `[weapon]` has been removed so attacks cannot fire twice. `ranged_attack` starts the logical attack state, fires on original `use_action` at absolute frame 47, and returns to idle through the one-shot state controller. Damage comes from the runtime stat (`[stats].damage`); cadence is constrained by clip duration and the configured minimum interval. Target is reselected through Core on the marker tick. The projectile still originates at the logical actor position (not a PAM muzzle socket).
- Walker uses a short leftward line targeting profile. It stops moving when a defender is in range, loops `eat`, deals damage on authored `bite` markers copied from the existing legacy combat catalog, and returns to walking when no target remains. Bite damage 10 and detection range 28 are provisional demo values. Both factions can now damage each other. Producer is a defender.
- `death.lua` starts the terminal `death` state where configured and despawns when it receives `__finished`; a persistent flag prevents the previous attack's completion from removing a newly dead actor. Actors without a configured death clip are removed immediately. The Core continues to release occupied cells at death. The original zombie `die` clip begins at frame 412 and stops at 466.

## Missing original assets

The supplied pre54 source archive contains original Peashooter and tutorial zombie PAM JSON, atlases and the legacy pea projectile sprite. It contains neither the original Sunflower PAM/atlas nor an original sun PNG or atlas region. These are not included or substituted in pre56. Producer still credits `sun` directly and is a placeholder; there is no separate collectible sun object in the demo. To connect the original art supply the Sunflower decoded PAM JSON (or raw PAM plus the corresponding textures/atlas mapping), the sun sprite PNG or its atlas and region, or the original RSB/OBB from which to extract them. For Sunflower we can register the `producer` definition in `assets/animations/catalog.toml` and map the images in `atlas.toml`. The sun sprite can be connected to the resource pickup presentation once that mechanic is specified.

The source archive is based on pre54; local user changes (e.g. damage 1500) are not present. Restore that value in `[stats].damage` if desired.

## Run

```
cargo test --test creator_combat_components --no-default-features
cargo test --test creator --no-default-features
cargo test --test creator_presentation --no-default-features
cargo run --no-default-features --features creator --bin veles-creator
```

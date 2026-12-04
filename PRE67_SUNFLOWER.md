# pre67 — Sunflower presentation

- Added temporary, locally authored two-layer sunflower artwork and a 24 fps PAM-compatible JSON timeline: 36 idle frames and 18 production frames.
- Added matching inventory PNG, catalog entries and atlas regions. No original Sunflower PAM/atlas was supplied; this is a replacement asset, not a rip. To use original art, replace the catalog PAM and atlas regions and adjust entity origin/scale.
- The existing `produce_object.lua` optionally plays the configured one-shot state when it spawns the collectible. It remains usable with non-animated objects. Production remains once per 150 ticks (5 seconds at 30 Hz), worth 25 sun per collected object. No balance changes.
- Both playtest levels automatically use the new art through the shared sunflower definition. No new engine features or dependencies. Sky sun and other plants are not part of this release.
- Rust integration test added; compilation and runtime GUI testing unavailable in the packaging environment.

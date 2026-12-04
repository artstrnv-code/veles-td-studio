# pre41 — Spatial broad phase

`src/spatial.rs` is an internal, ephemeral 2D AABB index. It sorts X interval minima and builds prefix maximum X endpoints; binary searches bound the candidate interval, and Y rejection prunes it further. Candidate indices are returned in original order. The existing exact `overlaps`, `Detection::contains` and `segment_aabb_t` remain the narrow phase. Candidate bounds are conservative f64 intervals padded for f32 rounding; non-finite or extreme inputs (absolute value above 1e15) fall back to exhaustive candidates. The index is never serialized.

- ContactTracker builds once per collision step, tests each candidate pair once, and preserves ordered enter/stay/exit and sensor events.
- Automatic weapon targeting builds an actor-position index once per weapon phase; checks current HP, faction, geometry and ranking for each attacker. Circle, rectangle and sector use bounding boxes; All and Line use exhaustive fallback. Rust and Lua predicates share the candidate set. Lua still sees all built-in candidates, including those rejected by Rust.
- Projectile phase indexes existing target collider snapshots once; swept AABB includes radius. Original lane filtering, nearest impact and public-ID tie break remain. Current HP is checked before impact.
- Standalone Game target queries remain exhaustive (sorted by public ID); no persistent cache to invalidate when public methods change a world outside ticks.

Worst case remains quadratic for overlapping or very wide objects. There is no promised speedup for every scene. No benchmark of the Rust engine was run. Unit tests exercise sparse candidate count, reference collision and projectile math, and target geometry. Integration tests compare indexed weapon selections with exhaustive public queries and check event ordering, checkpoints and projectile ties.

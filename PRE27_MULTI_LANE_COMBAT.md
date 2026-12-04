# pre27 — Multi-lane combat

## Scope

This is a combat integration fixture, not a full PvZ2 level. It follows pre26's
original animation, equipment and pea assets. No balance or asset changes.
The old one-on-one scene remains the default and is available with B/C.

## Runtime API

`AnimatedBattle` in `src/animated_combat.rs` generalizes `AnimatedDuel`:

- `new(config)` validates the shared ranged/melee profile.
- `add_ranged(game, id, lane)` / `add_melee(game, id, lane)` register existing
  living animated entities, apply the profile's hitbox and set a logical lane.
- `request_shot(id)` / `request_all_shots()` queue manual attacks.
- `melee_target(id)` returns the current victim (updated each simulation tick).
- `step(game, atlas, attachments)` runs ONE ECS tick for all participants;
  `advance(...)` accumulates time and retains unprocessed fixed-tick backlog.
- `auto_shoot` and `walking` are host/debug controls for the whole fixture.
- `defeat_melee(game, id)` applies debug damage through the existing Game API.

The previous `AnimatedDuel` API is retained as a two-actor facade over the same
controller; both participants receive lane 0. IDs are treated as stable handles.

Each ranged actor has its own cooldown, queued shot and playing-attack flag.
Each melee actor chooses the nearest living enemy plant ahead, in its lane, and
within reach; changing victim restarts the bite clip. Ties use ascending ID.
A dead victim cannot receive a bite, and a dead attacker cannot deal damage.
Dead ranged actors are removed; melee actors remain until their death clip stops.

`Game::set_combat_lane(id, Option<i32>)` sets/clears an optional logical lane;
`Game::combat_lane(id)` reads it. A projectile snapshots its owner's lane at
creation; tagged shots only collide with targets tagged with that same lane.
Untagged shots keep the former free-form collision behavior. This does not change
other targeting systems or generic contact notifications. Lane tags are a Rust
Game API in this release, not a new Lua API.

## Visual integration

```
cargo run --features graphics --example original_pam_combat
```

- M: restart with four Peashooters and four zombies on three logical lanes, two
  Coneheads. Edit `content/multi_lane_demo.toml` to change this fixture (compiled
  into this example via include_str, so re-run Cargo after changes).
- B: regular duel. C or on-screen button: Conehead duel. R: restart current mode.
- Space: toggle automatic firing for all ranged actors. S: request a shot from
  each ranged actor. W: toggle movement of melee actors. D: debug defeat all
  melee actors. Esc: exit.

Rendering uses the existing exact PAM affine meshes, original pea texture,
per-actor damage appearance and hit tint. No changes to the PAM decoder.

## Tests

```
cargo test --test multi_lane_combat
cargo test --test animated_combat
cargo test --test equipment
cargo test
```

Seven new tests cover overlapping lane hitboxes, two simultaneous shooters with
one ECS tick, independent bites, nearest target selection/retargeting, first
projectile impact, immutable launch lane after owner removal, and invalid
registration. Existing duel and equipment tests remain in the project.

## Limitations

The battle uses a shared attack profile and horizontal facing directions; it is
not a replacement for the free-form targeting API. The controller owns the
animation-event stream and assumes at most one authored PAM frame per simulation
tick (30 Hz for this fixture). No integration with the Lua event scheduler in
this release. No final board/grid placement, waves, resources, or win/loss rules.
No zombie-to-zombie blocking, as before. These are separate gameplay decisions.

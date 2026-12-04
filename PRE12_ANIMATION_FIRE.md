# PvZ2 Engine pre12 — animation controls + manual fire

## Implementation

- Existing PAM asset includes `idle` at frame 0, `attack` at frame 31,
  `use_action` at frame 47, and a stop frame at frame 61.
- `S` selects `attack` non-looping. The input does **not** spawn a projectile.
  The fixed-step animation runtime emits `use_action` and the visual demo then
  calls the existing `Game::fire_projectile` API.
- A single attack cannot be restarted until completion. Its `use_action`
  spawns a single projectile from a normal ECS entity.
- Once the clip stops, the demo returns to `idle` looping. No permanent
  weapon is installed on the plant, preventing additional automatic shots.
- The projectile visual follows `Game::position` and disappears when its
  gameplay entity is removed on collision or expiry.
- This is an input demo, not a complete player-control, gameplay,
  projectile-art, or ability-binding system.

## Keys in visual_demo

| Key | Effect |
| --- | --- |
| S | Start one manual attack if not already attacking |
| P | Pause or resume animation |
| + / - | Adjust animation playback speed (0.25x–4x) |
| R | Reset the animation to `idle` |
| T | Textures / debug markers |
| C | Costume variants |
| G | Compare sprite geometry |
| Esc | Exit |

## Run on Windows

From inside the stable `pvz2_engine` directory:

```powershell
cargo test
cargo run --features graphics --example visual_demo
```

Check the console for:
- `[ANIMATION] attack started`
- `[COMBAT] PAM frame 47 use_action -> projectile ...`
- `[ANIMATION] attack finished -> idle`
- `[COMBAT] projectile ... removed (hit or expired)`

## Tests

`tests/animation_controls.rs` adds four headless tests:
1. Pause retains frame and resume advances.
2. Non-looping attack emits exactly one action.
3. A shot triggered by the PAM event damages a zombie.
4. The Game-level pause, state and speed API works.

## Known limitations

- Full Bevy compilation/testing unavailable in release author's environment.
- The pre11.1 heuristic sprite matching and one leaf's flipped appearance remain unchanged.
- The projectile uses a green placeholder circle rather than an imported PAM/texture.
- Manual attacks are a demo mechanism; no gameplay bindings to Lua events yet.

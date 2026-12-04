# pre26 — Armor, damage states and original pea

Based on pre25. No changes to binary PAM decoder, affine renderer, authored animation timelines or duel attack scheduling.

## Core

`Armor` is an optional ECS component. One equipment slot per actor for now. `Game::equip_armor`, `remove_armor`, `armor`, `max_health`. All damage uses the common pipeline: resistance → armor absorption → remaining damage to health. Equipment at zero remains queryable until removed or replaced. Repeated hits do not emit another armor-broken event. `Damage` reports damage routed to the body (may be zero; retains old overkill semantics), `ArmorDamaged` reports absorbed amount and remaining/max durability; `ArmorBroken` is emitted once on depletion. Source ID is propagated for direct, projectile and periodic damage. Untyped damage also affects armor. `D` in the duel defeats both armor and body.

## Lua and queued API

```lua
engine.equip_armor(id, "base:cone", 370)
engine.on("armor_damaged", function(e)
    print(e.key, e.amount, e.remaining, e.max)
end)
engine.on("armor_broken", function(e)
    engine.set_sprite_visible(e.target, "zombie_armor_cone_norm", false)
end)
-- engine.remove_armor(id)
```

These commands are applied through GameApi, not direct ECS mutations. `DamageAppearance` is a generic TOML-driven presentation adapter; the visual duel invokes `sync` at spawn and after damage. It is not automatically attached to every object in the engine. Other project hosts can use the same adapter or provide custom Lua presentation rules. Switching PAM visibility is atomic for invalid names and does not reset the animation. This release does not add a multi-slot inventory.

## Visual duel

C / screen button: restart as Conehead. B: Browncoat. R: same variant. Cone: 370 additional durability, body 190 HP, shot 20. These are **provisional test values**, not an assertion of original balance. Cone thresholds: 66% and 33%; at 0 armor is hidden. Outer arm damaged at 50% body HP. Normal and damaged original PAM slots are in `content/cone_damage.toml`. Hit tint is a presentation-only 0.12-second red flash; falling armor and detached limb physics are not implemented. The original death animation remains. No change to hitboxes or shooting frequency.

The pea texture is a direct ETC1+A8 decode/crop from the user's RSB v4 `PeaEffects_1536` group (offset 146542592, packed group bytes 24576, image 1024x128, PTX format 147). RTON ID `IMAGE_EFFECTS_T_PEA_PROJECTILE_T_PEA_PROJECTILE_39X36`: x=961, y=1, width=50, height=46. Source atlas `IMAGE_ATLAS_PEAEFFECTS_1536_00`. `assets/projectiles/pea.png` is that crop, rendered at 26x24 game units to approximately match existing radius 12. The original pea splash is not implemented.

## Tests

```
cargo test --test equipment
cargo test --test animated_combat
cargo test
cargo run --features graphics --example original_pam_combat
```

Offline checked original sprite names, atlas crop and five reference poses in `render_reference/damage_stages.png`, and source archive/config integrity. Rust/Cargo unavailable in build environment, so compilation and execution of Rust tests remain unverified.

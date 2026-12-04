# pre37 — Entity lifecycle

Game is the owner of its ECS entities and runtime interaction state. `LifecycleState` is a derived public view (not a duplicate ECS component): `Active` for a live actor or an object without health such as a projectile, `Dead` for a present actor at zero HP, `Missing` for an absent public ID. `Game::active_objects()` returns active IDs in ascending order.

## Death vs. removal

- Damage and HP-stat recalculation call the same death boundary on the transition from positive to zero HP. `Died` is emitted once for that transition, then existing contact/trigger exits are emitted and placement cells released. Zero-HP actors cannot reserve a footprint. A definition that starts at zero HP is inactive from creation, not a positive-to-zero transition.
- Dead actors stop autonomous movement, automatic combat (existing guard), contact generation and Lua `on_update`. Their transforms, animation players, parent relations and behavior bindings remain until despawn, so the project can play a death animation or implement death effects. A parent can still move its child transform. Ability cooldowns and periodic-status expiration retain their existing logic; speed effects and formula time associated with movement stop advancing for dead actors.
- `refresh_stats` preserves zero HP for dead actors: changing level or mint state is not resurrection. Explicit revival/transform APIs are not part of this release.
- `Game::despawn` resolves children by the existing parent policy (recursive removal or detach), then calls one cleanup function for the entity's placement, contacts, path, animation controller, host/Lua targeting predicate, ECS record and public ID map. Pending already-emitted events are not erased. Existing projectiles may outlive their owner.
- Explicit host commands and animation commands are not universally forbidden for dead objects; project-specific death effects may need them. This is not a full general interaction policy yet.

## Lua lifecycle

A behavior can declare `on_death` alongside `on_spawn`, `on_update` and `on_despawn`. `ctx.id`, `ctx.tick`, `ctx.dt` use the existing callback context. The global `died` event is unchanged. Strict, resilient and diagnostic dispatch use the same death hook. Bindings are removed on despawn, not on death. Host scene transitions still require `LuaRuntime::reset_scene_bindings()`; the VM is not serialized or reset automatically. Hook delivery is deferred: if a callback fails, existing strict replay/quarantine semantics apply.

```lua
engine.bind_behavior(actor_id, {
    on_death = function(ctx)
        -- Project defines its own death presentation or effects.
        engine.play_animation(ctx.id, "death", false)
    end
})
```

Core does not choose a death animation or despawn delay. `AnimatedBattle` continues to own those rules for the demonstration.

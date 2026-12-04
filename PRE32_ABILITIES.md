# pre32 — Paid abilities and readiness

Extends the pre8 ability system rather than introducing a second action system.
The core `Game` gives normal spawned actors an independent ResourceBank from
pre29. Projectiles still lack ability slots and resource banks. Board-level sun
remains a separate scope; this release does not connect that bank to actors.

```rust
use pvz2_engine::abilities::{AbilitySpec, AbilityReadiness};
game.define_entity_resource(actor, "mana", 40, 100)?;
game.configure_ability_spec(actor, "dash".into(), AbilitySpec {
    cooldown_seconds: 2.0,
    costs: vec![("mana".into(), 20)],
})?;
if game.ability_readiness(actor, "dash")? == AbilityReadiness::Ready {
    game.activate_ability(actor, "dash")?;
}
```

Readiness: Ready, Missing, Disabled, Cooldown, Dead, InsufficientResources.
An undefined resource is a configuration error (`GameError`), not insufficient
funds. Duplicate keys aggregate and overflow is rejected. Failed activation
never debits resources or starts a cooldown. Successful activation debits all
costs, starts the cooldown, then emits the existing AbilityActivated event.
A later failing subscriber does not roll back an already accepted activation;
this is the existing event boundary, not a transaction across Lua execution.

Cooldowns use integer tick counts at the game's 30/60 Hz rate (the existing
seconds_to_ticks rounding policy; positive durations capped at u32::MAX ticks).
Zero cooldown is supported. Disabling does not pause countdowns. Reconfiguring
resets cooldown and enables the ability. `remove_ability` removes the slot, not
its associated resources. The existing Game/GameApi `configure_ability` and
`activate_ability` remain the free-ability interface. Low-level AbilitySlots
methods/fields changed to use specs, resource banks and integer ticks.

New direct Rust API: configure_ability_spec, ability_readiness,
set_ability_enabled, remove_ability, define_entity_resource,
credit_entity_resource, entity_resources (read-only). The mutation methods are
also available through the command queue; query methods are direct Rust only.
`ResourceBank::can_spend_all` is a non-mutating counterpart to atomic spending.

```lua
engine.define_entity_resource(actor, 'mana', 40, 100)
engine.configure_paid_ability(actor, 'dash', 2.0, {mana=20})
engine.on('ability_activated', function(e)
    if e.key == 'dash' then
        -- enqueue project-specific effects here
    end
end)
engine.activate_ability(actor, 'dash')
```

Additional queued Lua functions: `credit_entity_resource`,
`set_ability_enabled`, `remove_ability`. Lua activation queues a request, not a
synchronous readiness result. No new targets, effects, graphical UI, shared
team resource scopes or TOML schema in this release.

Verification: six new integration tests in `tests/paid_abilities.rs`. Existing
pre8 integration tests are retained. No Cargo/rustc installed; no Rust test or
visual runtime execution was possible.

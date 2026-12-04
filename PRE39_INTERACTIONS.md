# pre39 — Universal object interactions (included in pre40)

`interactions.rs` defines a named, opt-in action contract. `core/project_runtime.rs`
owns per-target action registries and dispatches one `GameEvent::Interaction` per
valid request. There is no built-in game-specific effect, control input or faction rule.

## Rust API

```rust
use pvz2_engine::interactions::{InteractionSpec, InteractionOutcome};
game.configure_interaction(target, "use", InteractionSpec {
    max_distance: Some(64.0), enabled: true,
})?;
let ready = game.interaction_readiness(actor, target, "use");
let outcome = game.request_interaction(actor, target, "use")?;
game.remove_interaction(target, "use")?;
```

`interaction_spec` reads a registered action; configuration replaces the old spec.
`GameApi::interaction(InteractionCommand)` queues the same operations. Requests are
checked when executed; missing/dead source or target, unknown action, disabled action
and out-of-range requests are normal outcomes and do not abort the command batch.
Malformed keys/configuration are API errors. Range is inclusive, center-to-center
in world units; `None` is unlimited. Self-interactions are permitted. Explicit
requests are possible while paused, like existing direct world commands. Project code
can impose further policy (faction, payment, line-of-sight, cooldown, etc.).

## Lua API

```lua
engine.interaction_configure(target, 'use', 64, true) -- nil distance = unlimited
engine.on('interaction', function(e)
    if e.accepted and e.key == 'use' then
        -- Project-specific effects are queued here.
    end
end)
engine.interact(actor, target, 'use')
engine.interaction_remove(target, 'use')
```

Event fields: `source`, `target`, `key`, `outcome`, `accepted`, plus the existing
`type` and `tick` fields. Outcomes: `accepted`, `inactive_source`, `inactive_target`,
`unknown_action`, `disabled`, `out_of_range`. A request issued from a handler produces
its event for a later dispatch, not recursively inside the handler. Accepted means
valid at request execution, not guaranteed successful game effect; re-check any
conditions that may change before delivery. Requests do not reserve or charge resources.

Registrations are removed on death/despawn and reset on scene replacement. Checkpoint
v3 stores registered actions and pending interaction events. v1/v2 are accepted.

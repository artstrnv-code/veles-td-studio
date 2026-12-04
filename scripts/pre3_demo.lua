-- Values below are sample entity IDs only; the runtime needs live IDs from Game.spawn.
-- The script API enqueues commands; the Rust game applies them at a tick boundary.
engine.set_level(1, 6)
engine.set_mint(1, true)
engine.apply_speed_effect(2, "ice", 0.5, 5.0)
engine.apply_speed_effect(2, "cloud", 0.7, 3.0)
engine.deal_typed_damage(2, 20, "fire")

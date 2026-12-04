-- Commands are queued; call game.apply(&mut api) on the Rust side to apply them.
-- Replace IDs 1 and 2 with actual IDs returned by Game::spawn.
engine.set_faction(1, "plants")
engine.set_faction(2, "zombies")
engine.set_direction(2, -1.0, 0.0)
engine.set_collider(1, 30.0, 40.0, false)
engine.set_collider(2, 30.0, 40.0, false)
engine.deal_damage_from(1, 2, 20.0, "physical")

# pre44 — Shared fixed-tick combat pipeline

Game owns the fixed-tick sequence. The internal hooks bracket the existing movement/status/automatic weapon/projectile/contact/animation phases. AnimatedBattle no longer calls Game::step inside a second clock; it prepares animation attacks before the shared simulation and resolves its owned animation events afterwards, before terminal scene rule evaluation. Existing damage and projectile functions are reused. The board uses the same hooks instead of nesting a battle step.

AnimatedBattle registration transfers attack ownership to the animation adapter, removing an existing automatic Weapon. `Game::configure_weapon` rejects an actor with animation attack ownership. Registration in a second AnimatedBattle is rejected. The owner marker is serialized in Game checkpoint v4. Legacy board session migration claims ownership without restarting the attack animation or cooldown. Direct plain ticks are rejected for animation-owned actors, preventing unnoticed loss of animation attacks.

Animation events for actors outside the battle remain in Game's queue for their consumers. Battle participants' events are still owned by the battle; there is no general event multicast yet. Existing attacks still use their authored PAM event and attachment socket; no balance or assets changed.

## Remaining work

The automatic Weapon scheduler and the AnimatedBattle-specific target/cooldown/animation state still exist as different attack strategies. AnimatedBattle itself is not an ECS-owned generic weapon definition or an independent Lua-driven runtime. A common tick and exclusive attack ownership do not constitute complete fusion of those strategies. A standalone animated world still needs a matching host controller; the current board saves serialize it as part of a session. No new editor or gameplay content was added.

## Verification

Four new tests in tests/board_level.rs cover shared clock/resource/pause, no duplicate runtime and saved catch-up backlog, exclusive weapon ownership across a session restore, and the Game terminal status event. The existing legacy session regression and board API call sites were updated. Cargo/rustc unavailable in this environment; compilation and test execution have not been performed.

```
cargo test --test board_level
cargo test --test animated_combat
cargo test --test multi_lane_combat
cargo test --test checkpoints
cargo test --test scenes
cargo test
cargo run --features graphics --example original_pam_combat
```

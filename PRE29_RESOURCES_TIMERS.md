# pre29 — Resources & Timers

New renderer-independent Rust APIs: `resources::ResourceBank` and `timers::TimerBank`.
Each instance is an independent scope; ownership is managed by the caller (scene, team, object).
There is no automatic global registration in `Game` or Lua binding in this release.

## Resource API

```rust
use pvz2_engine::resources::ResourceBank;
let mut bank = ResourceBank::default();
bank.define("mana", 40, 100)?;
bank.define("gold", 10, 500)?;
let paid = bank.spend_all(&[("mana", 15), ("gold", 5)])?;
assert!(paid);
assert_eq!(bank.credit("mana", 100)?, 75);
# Ok::<(), pvz2_engine::GameError>(())
```

Integer u64 balances; capacity is explicit. Unknown/duplicate/blank keys return errors.
`credit` clips to capacity and returns actual credit. `spend` and `spend_all` return false
without mutation for insufficient funds. Compound costs validate and aggregate duplicate keys
before spending; overflow is rejected. `balance` gives a read-only snapshot.

## Timer API

```rust
use pvz2_engine::{GameTick, timers::{TimerBank, TimerMode, duration_ticks}};
let mut timers = TimerBank::default();
timers.start("income", duration_ticks(5., GameTick::Hz30)?, TimerMode::Repeat)?;
for _ in 0..149 { assert!(timers.tick().is_empty()); }
assert_eq!(timers.tick(), vec![String::from("income")]);
# Ok::<(), pvz2_engine::GameError>(())
```

Call `tick` exactly once per completed simulation tick. No wall clock dependency.
`Once` removes expired timer; `Repeat` reloads its period. Same-tick expirations are returned
in lexical key order. `state`, `cancel`, `set_paused`, `restart` operate on named timers;
restart resets remaining ticks and preserves pause state. Duration conversion rounds upward.
Zero, negative, non-finite and overflowing durations are rejected.

## Integration

BoardLevel retains its existing public API and TOML configuration. Sun is now a named resource
with u32::MAX capacity for compatibility; passive income uses a repeating timer. Payment happens
after actor setup; failed placements remain free. The timer advances after a successful combat step
and stops when the board stops. Recreating a board creates new independent banks. Existing timeline,
abilities, status timers and assets are unchanged; consolidation of those timers is deferred.

## Verification

Added six standalone integration tests and one board regression. Existing eight board tests retained.
Cargo/rustc are unavailable in the build environment; Rust compilation, test execution and graphics
are unverified. Run `cargo test --test resources_timers`, `cargo test --test board_level`, `cargo test`,
and `cargo run --features graphics --example original_pam_combat` locally.

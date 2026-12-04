# pre47 — opt-in diagnostics

`Game::set_profiling(true)` starts a new measurement window. The default is disabled;
no `Instant::now()` is called by the instrumentation while disabled. The profile is
not part of a checkpoint and never controls simulation. Successful scene replacement,
checkpoint restore, or ProjectRuntime reload preserves the enabled flag but clears
measurements. Failed staged replacements leave measurements intact.

`profile_report()` returns `Option<&ProfileReport>`; `reset_profile()` clears counters
if enabled. The aggregate stores sample count, total nanoseconds and maximum nanoseconds
per stage, not unbounded per-frame history. `StageStats::mean_ns()` is `None` before a sample.

| Stage | Scope |
|---|---|
| Core | Entire fixed-step attempt, including precondition failures and idle attempts |
| Preparation | Lua snapshot, wave spawns, before hook and ability timers |
| Movement | Movement, formula advance, transform propagation and movement events |
| Status | Periodic effects |
| Combat | Weapon targeting (including Lua predicates) and projectile simulation |
| Collision | Contacts and triggers |
| Animation | Tick increment, animation controllers, player and animation events |
| SceneRules | Scene timers, after hook, outcome evaluation and status events |
| LuaDispatch | Global/entity dispatch and application of queued commands in scripted step APIs |

Core includes its subphases, so adding all rows would double-count time. Subphase
samples count completed phases; a failed phase contributes to Core but not its own row.
Core calls are partitioned into successful advanced, idle and failed calls. A Lua dispatch
failure after a completed core step increments `lua_errors`, not `core_errors`. Quarantined
callback faults returned in diagnostic/resilient mode increment `lua_faults`. Plain direct
calls to dispatch APIs outside scripted step wrappers are not timed. Failed calls may have
partially mutated state under the existing engine contract. No automatic rollback is added.
No GPU/rendering timing, memory measurements, percentiles or speedup claims are provided.

```powershell
cargo run --no-default-features -- --project projects/neutral_demo --ticks 300 --profile
cargo run --no-default-features -- --project projects/neutral_demo --ticks 300 --profile-json
cargo run --no-default-features -- --project projects/neutral_demo --ticks 30 --diagnostic --profile
```

`--profile-json` emits one engine JSON report after successful load (including on a tick failure);
load/argument errors are stderr only. Project Lua `print` output is not redirected, so scripts
that write to stdout can mix their logs with the JSON report. The bundled neutral demo does not print. Nanoseconds are integers; text mode shows microseconds.
`--diagnostic` opts into existing callback quarantine, prints faults to stderr and returns
failure exit status if any were seen. Default strict behavior is preserved. Reports describe
actual executed calls, not requested tick counts. Timings include instrumentation overhead.

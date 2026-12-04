//! Opt-in wall-clock measurements. Never used to make simulation decisions.
use serde::Serialize;
use std::{collections::BTreeMap, time::{Duration, Instant}};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TickStage {
    Core, Preparation, Movement, Status, Combat, Collision, Animation, SceneRules, LuaDispatch,
}

/// Constant-size aggregate per stage; no per-tick history or allocations for samples.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct StageStats {
    pub samples: u64,
    pub total_ns: u64,
    pub max_ns: u64,
}
impl StageStats {
    pub fn mean_ns(&self) -> Option<f64> {
        (self.samples != 0).then(|| self.total_ns as f64 / self.samples as f64)
    }
    fn record(&mut self, elapsed: Duration) {
        let ns = elapsed.as_nanos().min(u64::MAX as u128) as u64;
        self.samples = self.samples.saturating_add(1);
        self.total_ns = self.total_ns.saturating_add(ns);
        self.max_ns = self.max_ns.max(ns);
    }
}

/// Core includes preparation through scene rules; do not add it to its subphases.
/// LuaDispatch is measured separately, including idle calls that dispatch events.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ProfileReport {
    pub core_calls: u64,
    pub advanced_calls: u64,
    pub idle_calls: u64,
    pub core_errors: u64,
    pub lua_errors: u64,
    pub lua_faults: u64,
    pub stages: BTreeMap<TickStage, StageStats>,
}
impl ProfileReport {
    pub(crate) fn record(&mut self, stage: TickStage, start: Instant) {
        self.stages.entry(stage).or_default().record(start.elapsed());
    }
    pub(crate) fn record_core(&mut self, start: Instant, advanced: bool, failed: bool) {
        self.record(TickStage::Core, start);
        self.core_calls = self.core_calls.saturating_add(1);
        // Failed calls may partially mutate the world. Do not count them as successful ticks.
        let counter = if failed { &mut self.core_errors } else if advanced {
            &mut self.advanced_calls
        } else { &mut self.idle_calls };
        *counter = counter.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aggregates_known_durations() {
        let mut stats = StageStats::default();
        assert_eq!(stats.mean_ns(), None);
        stats.record(Duration::from_nanos(10));
        stats.record(Duration::from_nanos(30));
        assert_eq!((stats.samples, stats.total_ns, stats.max_ns), (2, 40, 30));
        assert_eq!(stats.mean_ns(), Some(20.));
    }
}

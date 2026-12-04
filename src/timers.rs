//! Deterministic, simulation-driven timers. No wall clock or renderer dependency.
use std::collections::BTreeMap;
use crate::{GameError, GameTick};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TimerMode { Once, Repeat }
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TimerState { pub period: u64, pub remaining: u64, pub mode: TimerMode, pub paused: bool }
#[derive(Default, Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct TimerBank { timers: BTreeMap<String, TimerState> }

/// Round up: a timer never fires before the requested simulation duration.
pub fn duration_ticks(seconds: f64, tick: GameTick) -> Result<u64, GameError> {
    let raw = (seconds * f64::from(tick.hertz())).ceil();
    if !seconds.is_finite() || seconds <= 0. || !raw.is_finite() || raw >= u64::MAX as f64 {
        return Err(GameError::InvalidCommand("invalid timer duration".into()));
    }
    Ok((raw as u64).max(1))
}
impl TimerBank {
    pub(crate) fn valid(&self) -> bool { self.iter().all(|(k,t)| !k.trim().is_empty() && t.period > 0 && t.remaining > 0 && t.remaining <= t.period) }
    pub fn start(&mut self, key: &str, period: u64, mode: TimerMode) -> Result<(), GameError> {
        if key.trim().is_empty() || period == 0 || self.timers.contains_key(key) {
            return Err(GameError::InvalidCommand(format!("invalid or duplicate timer: {key}")));
        }
        self.timers.insert(key.into(), TimerState { period, remaining: period, mode, paused: false });
        Ok(())
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, TimerState)> {
        self.timers.iter().map(|(key, value)| (key.as_str(), *value))
    }
    pub fn state(&self, key: &str) -> Option<TimerState> { self.timers.get(key).copied() }
    pub fn cancel(&mut self, key: &str) -> bool { self.timers.remove(key).is_some() }
    pub fn set_paused(&mut self, key: &str, paused: bool) -> bool {
        if let Some(timer) = self.timers.get_mut(key) { timer.paused = paused; true } else { false }
    }
    pub fn restart(&mut self, key: &str) -> bool {
        if let Some(timer) = self.timers.get_mut(key) { timer.remaining = timer.period; true } else { false }
    }
    /// Advance exactly one simulation tick. Return expired keys in lexical order.
    /// One-shot timers are removed; repeating timers retain their original phase.
    pub fn tick(&mut self) -> Vec<String> {
        let mut expired = Vec::new();
        self.timers.retain(|key, timer| {
            if timer.paused { return true; }
            timer.remaining -= 1;
            if timer.remaining != 0 { return true; }
            expired.push(key.clone());
            if timer.mode == TimerMode::Once { return false; }
            timer.remaining = timer.period;
            true
        });
        expired
    }
}

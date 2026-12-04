//! Generic integer economy. Each bank is an independent scope (level, team, etc.).
use std::collections::BTreeMap;
use crate::GameError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ResourceBalance { pub amount: u64, pub capacity: u64 }

#[derive(bevy_ecs::prelude::Component, Default, Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct ResourceBank { balances: BTreeMap<String, ResourceBalance> }
impl ResourceBank {
    pub(crate) fn valid(&self) -> bool { self.iter().all(|(k,r)| !k.trim().is_empty() && r.amount <= r.capacity) }
    pub fn define(&mut self, key: &str, initial: u64, capacity: u64) -> Result<(), GameError> {
        if key.trim().is_empty() || initial > capacity || self.balances.contains_key(key) {
            return Err(GameError::InvalidCommand(format!("invalid or duplicate resource: {key}")));
        }
        self.balances.insert(key.into(), ResourceBalance { amount: initial, capacity });
        Ok(())
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, ResourceBalance)> {
        self.balances.iter().map(|(key, value)| (key.as_str(), *value))
    }
    pub fn balance(&self, key: &str) -> Result<ResourceBalance, GameError> {
        self.balances.get(key).copied().ok_or_else(|| GameError::InvalidCommand(format!("unknown resource: {key}")))
    }
    fn get_mut(&mut self, key: &str) -> Result<&mut ResourceBalance, GameError> {
        self.balances.get_mut(key).ok_or_else(|| GameError::InvalidCommand(format!("unknown resource: {key}")))
    }
    /// Returns the actual credited amount; overflow is clipped at capacity.
    pub fn credit(&mut self, key: &str, amount: u64) -> Result<u64, GameError> {
        let balance = self.get_mut(key)?;
        let credited = amount.min(balance.capacity - balance.amount);
        balance.amount += credited;
        Ok(credited)
    }
    pub fn can_spend(&self, key: &str, amount: u64) -> Result<bool, GameError> {
        Ok(self.balance(key)?.amount >= amount)
    }
    /// Insufficient funds never change the balance.
    pub fn spend(&mut self, key: &str, amount: u64) -> Result<bool, GameError> {
        let balance = self.get_mut(key)?;
        if balance.amount < amount { return Ok(false); }
        balance.amount -= amount;
        Ok(true)
    }
    fn cost_totals<'a>(&self, costs: &[(&'a str, u64)]) -> Result<BTreeMap<&'a str, u64>, GameError> {
        let mut totals = BTreeMap::<&str, u64>::new();
        for &(key, amount) in costs {
            self.balance(key)?;
            let total = totals.entry(key).or_default();
            *total = total.checked_add(amount).ok_or_else(|| GameError::InvalidCommand("resource cost overflow".into()))?;
        }
        Ok(totals)
    }
    /// Read-only check using the same aggregated costs as atomic payment.
    pub fn can_spend_all(&self, costs: &[(&str, u64)]) -> Result<bool, GameError> {
        for (key, amount) in self.cost_totals(costs)? {
            if !self.can_spend(key, amount)? { return Ok(false); }
        }
        Ok(true)
    }
    /// Atomic multi-resource spending, including repeated keys.
    pub fn spend_all(&mut self, costs: &[(&str, u64)]) -> Result<bool, GameError> {
        let totals = self.cost_totals(costs)?;
        for (&key, &amount) in &totals {
            if !self.can_spend(key, amount)? { return Ok(false); }
        }
        for (key, amount) in totals { self.spend(key, amount)?; }
        Ok(true)
    }
}

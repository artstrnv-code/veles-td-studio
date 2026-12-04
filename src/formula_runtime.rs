//! Per-entity formula evaluation. Scripts and ECS never parse formula source text.
use crate::{
    api::GameError,
    content::{CachePolicy, PreparedDefinition},
    formula::{Random, VariableProvider},
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct FormulaState {
    pub level: u32,
    pub mastery: u32,
    pub mint: bool,
    pub time: f64,
    rng: Random,
    cache: BTreeMap<String, f64>,
}
impl FormulaState {
    pub(crate) fn valid(&self, definition: &PreparedDefinition) -> bool {
        self.time.is_finite() && self.time >= 0. && self.level > 0
            && self.cache.iter().all(|(k,v)| definition.formulas.contains_key(k) && v.is_finite())
    }
    pub fn new(def: &PreparedDefinition, seed: u64) -> Self {
        Self {
            level: def.level,
            mastery: def.mastery,
            mint: false,
            time: 0.0,
            rng: Random::new(seed),
            cache: BTreeMap::new(),
        }
    }
    pub fn invalidate(&mut self, def: &PreparedDefinition) {
        self.cache.retain(|key, _| {
            def.formulas
                .get(key)
                .is_some_and(|rule| rule.cache == CachePolicy::OnSpawn)
        });
    }
    pub fn set_level(&mut self, def: &PreparedDefinition, value: u32) {
        if self.level != value {
            self.level = value;
            self.invalidate(def);
        }
    }
    pub fn set_mint(&mut self, def: &PreparedDefinition, value: bool) {
        if self.mint != value {
            self.mint = value;
            self.invalidate(def);
        }
    }
    /// Resolve only the requested formula and its dependencies: unrelated random
    /// expressions must NOT consume random numbers as a side effect.
    pub fn sample(&mut self, def: &PreparedDefinition, name: &str) -> Result<f64, GameError> {
        self.eval_named(def, name, &mut BTreeMap::new())
    }
    fn eval_named(
        &mut self,
        def: &PreparedDefinition,
        name: &str,
        current: &mut BTreeMap<String, f64>,
    ) -> Result<f64, GameError> {
        if let Some(value) = current.get(name) {
            return Ok(*value);
        }
        let item = def
            .formulas
            .get(name)
            .ok_or_else(|| GameError::InvalidCommand(format!("unknown formula '{name}'")))?;
        let cacheable = match item.cache {
            CachePolicy::OnAccess => false,
            CachePolicy::OnSpawn | CachePolicy::OnChange => true,
            CachePolicy::Auto => !item.volatile,
        };
        if cacheable {
            if let Some(value) = self.cache.get(name) {
                return Ok(*value);
            }
        }
        let mut vars = BTreeMap::from([
            ("level".to_string(), self.level as f64),
            ("mastery".to_string(), self.mastery as f64),
            ("mint".to_string(), if self.mint { 1.0 } else { 0.0 }),
            ("time".to_string(), self.time),
        ]);
        for dep in item.expression.dependencies() {
            if def.formulas.contains_key(dep) {
                vars.insert(dep.clone(), self.eval_named(def, dep, current)?);
            }
        }
        let value = item
            .expression
            .evaluate(&Variables(&vars), &mut self.rng)
            .map_err(|e| GameError::InvalidCommand(format!("formula '{name}': {e}")))?;
        current.insert(name.to_string(), value);
        if cacheable {
            self.cache.insert(name.to_string(), value);
        }
        Ok(value)
    }
    /// Precompute spawn-scoped randomness before a level/mint change can occur.
    pub fn initialize(&mut self, def: &PreparedDefinition) -> Result<(), GameError> {
        for name in &def.order {
            if def.formulas[name].cache == CachePolicy::OnSpawn {
                self.sample(def, name)?;
            }
        }
        Ok(())
    }
    /// Time-dependent formulas should be queried on demand; time never invalidates a spawn-only cache.
    pub fn advance(&mut self, seconds: f64) {
        self.time += seconds;
    }
}
struct Variables<'a>(&'a BTreeMap<String, f64>);
impl VariableProvider for Variables<'_> {
    fn get_variable(&self, name: &str) -> Option<f64> {
        self.0.get(name).copied()
    }
}

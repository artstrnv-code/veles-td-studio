//! Authoring TOML -> compiled content. No TOML parsing occurs on a simulation tick.
use crate::{api::GameError, combat::WeaponSpec, formula::Formula, targeting::TargetingProfile};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Clone, Debug, Deserialize, serde::Serialize)]
pub struct Definition {
    pub id: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_faction")]
    pub faction: String,
    pub stats: Stats,
    /// Optional project-local Lua behavior factory path.
    #[serde(default)]
    pub script: Option<String>,
    #[serde(default)]
    pub weapon: Option<WeaponSpec>,
    #[serde(default)]
    pub targeting: Option<TargetingProfile>,
    #[serde(default)]
    pub formulas: BTreeMap<String, String>,
    #[serde(default)]
    pub rules: FormulaRules,
    #[serde(default)]
    pub formula_rules: BTreeMap<String, FormulaRule>,
    #[serde(default)]
    pub resistances: BTreeMap<String, f32>,
    #[serde(default = "default_level")]
    pub level: u32,
    #[serde(default)]
    pub mastery: u32,
}
fn default_faction() -> String {
    "neutral".to_owned()
}
fn default_level() -> u32 {
    1
}

#[derive(Clone, Debug, Deserialize, serde::Serialize)]
pub struct Stats {
    pub hp: f32,
    #[serde(default)]
    pub damage: f32,
    #[serde(default)]
    pub speed: f32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CachePolicy {
    Auto,
    OnSpawn,
    OnChange,
    OnAccess,
}
impl Default for CachePolicy {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Clone, Debug, Default, Deserialize, serde::Serialize)]
pub struct FormulaRules {
    #[serde(default)]
    pub cache: CachePolicy,
}
#[derive(Clone, Debug, Default, Deserialize, serde::Serialize)]
pub struct FormulaRule {
    pub cache: Option<CachePolicy>,
}

#[derive(Clone, Debug)]
pub struct CompiledEntry {
    pub expression: Formula,
    pub cache: CachePolicy,
    pub volatile: bool,
}

#[derive(Clone, Debug)]
pub struct PreparedDefinition {
    pub id: String,
    pub tags: BTreeSet<String>,
    pub faction: String,
    pub stats: Stats,
    pub weapon: Option<WeaponSpec>,
    pub targeting: Option<TargetingProfile>,
    pub formulas: BTreeMap<String, CompiledEntry>,
    pub order: Vec<String>,
    pub resistances: BTreeMap<String, f32>,
    pub level: u32,
    pub mastery: u32,
}

impl PreparedDefinition {
    pub fn compile(source: &Definition) -> Result<Self, GameError> {
        let mut formulas = BTreeMap::new();
        for (name, expr) in &source.formulas {
            if !valid_name(name) {
                return Err(GameError::InvalidContent(format!(
                    "invalid formula name '{name}'"
                )));
            }
            let expression = Formula::compile(expr)
                .map_err(|e| GameError::InvalidContent(format!("formula '{name}': {e}")))?;
            let cache = source
                .formula_rules
                .get(name)
                .and_then(|r| r.cache)
                .unwrap_or(source.rules.cache);
            formulas.insert(
                name.clone(),
                CompiledEntry {
                    expression,
                    cache,
                    volatile: false,
                },
            );
        }
        for name in source.formula_rules.keys() {
            if !formulas.contains_key(name) {
                return Err(GameError::InvalidContent(format!(
                    "rule for undefined formula '{name}'"
                )));
            }
        }
        // A topological order allows references such as projectile_damage = damage * 1.5.
        // The only implicit runtime variables in pre3 are level, mastery, mint and time.
        let mut order = Vec::new();
        let mut states = BTreeMap::<String, u8>::new();
        fn visit(
            name: &str,
            formulas: &BTreeMap<String, CompiledEntry>,
            states: &mut BTreeMap<String, u8>,
            order: &mut Vec<String>,
        ) -> Result<(), GameError> {
            if states.get(name) == Some(&2) {
                return Ok(());
            }
            if states.get(name) == Some(&1) {
                return Err(GameError::InvalidContent(format!(
                    "cyclic formula dependency at '{name}'"
                )));
            }
            states.insert(name.to_string(), 1);
            for dep in formulas[name].expression.dependencies() {
                if formulas.contains_key(dep) {
                    visit(dep, formulas, states, order)?;
                } else if !matches!(dep.as_str(), "level" | "mastery" | "mint" | "time") {
                    return Err(GameError::InvalidContent(format!(
                        "unknown variable '{dep}' in formula '{name}'"
                    )));
                }
            }
            states.insert(name.to_string(), 2);
            order.push(name.to_string());
            Ok(())
        }
        for name in formulas.keys() {
            visit(name, &formulas, &mut states, &mut order)?;
        }
        // Propagate volatility along dependency edges: auto-caching a formula that
        // references a random/time-dependent formula would freeze its result.
        for name in &order {
            let deps = formulas[name].expression.dependencies().clone();
            let volatile = formulas[name].expression.uses_random()
                || deps.contains("time")
                || deps.iter().any(|dep| {
                    formulas
                        .get(dep)
                        .is_some_and(|f| f.volatile || f.cache == CachePolicy::OnAccess)
                });
            formulas.get_mut(name).expect("known formula").volatile = volatile;
        }
        for (name, value) in [
            ("hp", source.stats.hp),
            ("damage", source.stats.damage),
            ("speed", source.stats.speed),
        ] {
            if !value.is_finite() || value < 0.0 {
                return Err(GameError::InvalidContent(format!(
                    "invalid {name} for {}",
                    source.id
                )));
            }
        }
        for (kind, resistance) in &source.resistances {
            if !valid_name(kind) || !resistance.is_finite() || *resistance > 100.0 {
                return Err(GameError::InvalidContent(format!(
                    "invalid resistance '{kind}' for {}",
                    source.id
                )));
            }
            // Negative resistance has NO arbitrary lower bound.
        }
        if let Some(weapon) = &source.weapon {
            weapon.validate().map_err(|e| {
                GameError::InvalidContent(format!("invalid weapon for {}: {e}", source.id))
            })?;
        }
        if let Some(profile) = &source.targeting {
            profile.validate().map_err(|e| {
                GameError::InvalidContent(format!("invalid targeting for {}: {e}", source.id))
            })?;
        }
        if source.level == 0 {
            return Err(GameError::InvalidContent("level must be >= 1".into()));
        }
        Ok(Self {
            id: source.id.clone(),
            tags: source.tags.iter().cloned().collect(),
            faction: source.faction.clone(),
            stats: source.stats.clone(),
            weapon: source.weapon.clone(),
            targeting: source.targeting.clone(),
            formulas,
            order,
            resistances: source.resistances.clone(),
            level: source.level,
            mastery: source.mastery,
        })
    }
}
fn valid_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Every definition has one numeric registry index; existing indices remain stable on replacement.
#[derive(Clone, Default)]
pub struct DefinitionRegistry {
    definitions: Vec<Definition>,
    prepared: Vec<PreparedDefinition>,
    by_id: HashMap<String, usize>,
}
impl DefinitionRegistry {
    pub fn add_toml(&mut self, source: &str) -> Result<usize, GameError> {
        let definition = parse_definition(source)?;
        self.add_definition(definition)
    }
    pub(crate) fn authored(&self) -> &[Definition] { &self.definitions }
    pub(crate) fn add_definition(&mut self, definition: Definition) -> Result<usize, GameError> {
        if definition.id.trim().is_empty() { return Err(GameError::InvalidContent("empty object id".into())); }
        if self.by_id.contains_key(&definition.id) {
            return Err(GameError::InvalidContent(format!(
                "duplicate id: {}",
                definition.id
            )));
        }
        let compiled = PreparedDefinition::compile(&definition)?;
        let index = self.definitions.len();
        self.by_id.insert(definition.id.clone(), index);
        self.definitions.push(definition);
        self.prepared.push(compiled);
        Ok(index)
    }
    /// Compiles BEFORE replacement. An invalid edit leaves the previous definition untouched.
    /// Live entities are intentionally not migrated automatically.
    pub fn replace_toml(&mut self, source: &str) -> Result<usize, GameError> {
        let definition = parse_definition(source)?;
        let index = self
            .key(&definition.id)
            .ok_or_else(|| GameError::UnknownDefinition(definition.id.clone()))?;
        let compiled = PreparedDefinition::compile(&definition)?;
        self.definitions[index] = definition;
        self.prepared[index] = compiled;
        Ok(index)
    }
    pub fn key(&self, id: &str) -> Option<usize> {
        self.by_id.get(id).copied()
    }
    pub fn get(&self, index: usize) -> Option<&Definition> {
        self.definitions.get(index)
    }
    pub fn prepared(&self, index: usize) -> Option<&PreparedDefinition> {
        self.prepared.get(index)
    }
}
fn parse_definition(source: &str) -> Result<Definition, GameError> {
    let definition: Definition =
        toml::from_str(source).map_err(|e| GameError::InvalidContent(e.to_string()))?;
    if definition.id.trim().is_empty() {
        return Err(GameError::InvalidContent("empty object id".into()));
    }
    Ok(definition)
}

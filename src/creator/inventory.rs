//! One player inventory for an authored scene. Uses existing ResourceBank and
//! Placement API. Card state belongs to the host session, not a global registry.
use crate::{Game, GameError, GameTick, GridPosition, api::ObjectId,
    placement::Footprint, scenes::{SceneCommand, SceneStatus}};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
fn err(s: impl Into<String>) -> GameError { GameError::InvalidCommand(s.into()) }
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InventoryItem { pub cost: u64, pub resource: String, pub cooldown: f64, pub icon: Option<PathBuf>, #[serde(default)] pub requires_cell_state: Option<String> }
impl InventoryItem {
    pub fn validate(&self) -> Result<(), GameError> {
        if self.requires_cell_state.as_ref().is_some_and(|p| p.trim().is_empty() || p.len()>100) || self.resource.trim().is_empty() || !self.cooldown.is_finite() || self.cooldown < 0. { return Err(err("invalid inventory item")); } Ok(())
    }
    fn ticks(&self, tick: GameTick) -> Result<u64, GameError> { if self.cooldown == 0. { Ok(0) } else { crate::timers::duration_ticks(self.cooldown, tick) } }
}
/// A generic inventory interaction tool. The target Lua component owns payment
/// and gameplay; the host only selects an occupied cell and dispatches an action.
#[derive(Clone, Debug, PartialEq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct InteractionTool {
    pub label: String,
    pub action: String,
    pub resource: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<PathBuf>,
}
impl Default for InteractionTool {
    fn default() -> Self { Self { label: "Use resource".into(), action: "use_resource".into(), resource: "resource".into(), icon: None } }
}
/// Presentation only. The host can use this configuration without changing gameplay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryDock { Top, #[default] Bottom }
#[derive(Clone, Debug, PartialEq, Deserialize, serde::Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct InventoryView {
    pub dock: InventoryDock,
    pub card_width: f32,
    pub card_height: f32,
    pub icon_size: f32,
    pub gap: f32,
    pub panel_color: [u8; 3],
    pub card_color: [u8; 3],
    pub selected_color: [u8; 3],
    pub text_color: [u8; 3],
    #[serde(skip_serializing_if = "Option::is_none")] pub card_background: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")] pub shovel_icon: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")] pub interaction_tool: Option<InteractionTool>,
    pub show_name: bool,
    pub show_cost: bool,
    pub show_cooldown: bool,
}
impl Default for InventoryView {
    fn default() -> Self { Self { dock: InventoryDock::Bottom, card_width: 100., card_height: 96., icon_size: 48., gap: 6., panel_color: [34,39,46], card_color: [55,65,75], selected_color: [126,194,255], text_color: [245,245,245], card_background: None, shovel_icon: None, interaction_tool: None, show_name: true, show_cost: true, show_cooldown: true } }
}
impl InventoryView {
    pub fn validate(&self) -> Result<(), GameError> {
        if !(64. ..=240.).contains(&self.card_width) || !(60. ..=160.).contains(&self.card_height) || !(0. ..=120.).contains(&self.icon_size) || !(0. ..=24.).contains(&self.gap) { return Err(err("invalid inventory view dimensions")); }
        if self.interaction_tool.as_ref().is_some_and(|t| t.label.trim().is_empty() || t.action.trim().is_empty() || t.action == "click" || t.resource.trim().is_empty()) { return Err(err("invalid inventory interaction tool")); }
        Ok(())
    }
    pub fn asset_paths(&self) -> impl Iterator<Item=&PathBuf> { self.card_background.iter().chain(self.shovel_icon.iter()).chain(self.interaction_tool.iter().filter_map(|t| t.icon.as_ref())) }
    pub fn is_default(&self) -> bool { *self == Self::default() }
}
#[derive(Clone, Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct InventoryConfig {
    #[serde(default)] pub entities: Vec<String>,
    #[serde(default)] pub choose: bool,
    #[serde(default)] pub shovel: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub slots: Option<usize>,
    #[serde(default = "default_layer")] pub layer: String,
    #[serde(default, skip_serializing_if = "InventoryView::is_default")] pub view: InventoryView,
}
fn default_layer() -> String { "structures".into() }
impl Default for InventoryConfig { fn default() -> Self { Self { entities: Vec::new(), choose: false, shovel: false, slots: None, layer: default_layer(), view: InventoryView::default() } } }
impl InventoryConfig {
    pub fn validate(&self) -> Result<(), GameError> {
        self.view.validate()?;
        if self.entities.iter().collect::<BTreeSet<_>>().len() != self.entities.len() || self.layer.trim().is_empty() || self.slots == Some(0) || self.slots.is_some_and(|s| s > self.entities.len()) || (self.choose && self.entities.is_empty()) { return Err(err("invalid inventory selection configuration")); } Ok(())
    }
}
pub struct Inventory { pub config: InventoryConfig, cards: BTreeMap<String, InventoryItem>, selected: Vec<String>, ready_at: BTreeMap<String, u64>, started: bool }
impl Inventory {
    pub fn new(config: InventoryConfig, catalog: &BTreeMap<String, InventoryItem>, game: &Game) -> Result<Self, GameError> {
        config.validate()?;
        let mut cards = BTreeMap::new();
        for id in &config.entities {
            let item = catalog.get(id).ok_or_else(|| err(format!("entity is not in inventory: {id}")))?;
            item.validate()?; item.ticks(if game.scene().tick_hz() == 30 { GameTick::Hz30 } else { GameTick::Hz60 })?;
            game.scene().resources().balance(&item.resource)?;
            cards.insert(id.clone(), item.clone());
        }
        if let Some(tool) = &config.view.interaction_tool { game.scene().resources().balance(&tool.resource)?; }
        if !cards.is_empty() || config.shovel || config.view.interaction_tool.is_some() {
            let grid = game.placement_grid().ok_or_else(|| err("inventory needs a placement grid"))?;
            // Layer existence is checked even when the first cell is blocked or occupied.
            if !grid.layers().any(|layer| layer == config.layer.as_str()) { return Err(err("inventory placement layer does not exist")); }
        }
        let started = !config.choose;
        let selected = if started { config.entities.iter().take(config.slots.unwrap_or(config.entities.len())).cloned().collect() } else { Vec::new() };
        Ok(Self { config, cards, selected, ready_at: BTreeMap::new(), started })
    }
    pub fn started(&self) -> bool { self.started }
    pub fn selected(&self) -> &[String] { &self.selected }
    pub fn item(&self, id: &str) -> Option<&InventoryItem> { self.cards.get(id) }
    pub fn slots(&self) -> usize { self.config.slots.unwrap_or(self.cards.len()) }
    pub fn toggle(&mut self, id: &str) -> Result<(), GameError> {
        if self.started || !self.cards.contains_key(id) { return Err(err("cannot select card")); }
        if let Some(i) = self.selected.iter().position(|x| x == id) { self.selected.remove(i); }
        else if self.selected.len() < self.slots() { self.selected.push(id.into()); }
        else { return Err(err("selection is full")); } Ok(())
    }
    pub fn start(&mut self) -> Result<(), GameError> {
        if self.selected.len() != self.slots() { return Err(err("fill all inventory slots first")); } self.started = true; Ok(())
    }
    pub fn remaining(&self, id: &str, game: &Game) -> u64 { self.ready_at.get(id).copied().unwrap_or(0).saturating_sub(game.scene().ticks()) }
    /// Remove an object from the configured placement layer, without refund.
    /// Scene objects outside this layer and collectible objects are unaffected.
    pub fn shovel(&self, game: &mut Game, cell: GridPosition) -> Result<bool, GameError> {
        if !self.config.shovel || !self.started || game.scene().status() != SceneStatus::Running { return Err(err("shovel unavailable")); }
        let grid = game.placement_grid().ok_or_else(|| err("missing placement grid"))?;
        let object = grid.occupant(&self.config.layer, cell).map_err(|e| err(e.to_string()))?;
        if let Some(id) = object { game.despawn(id)?; Ok(true) } else { Ok(false) }
    }
    pub fn use_interaction_tool(&self, game: &mut Game, lua: &crate::scripting::LuaRuntime, cell: GridPosition) -> Result<bool, GameError> {
        let tool = self.config.view.interaction_tool.as_ref().ok_or_else(|| err("interaction tool unavailable"))?;
        if !self.started || game.scene().status() != SceneStatus::Running { return Ok(false); }
        // Register any newly placed objects and settle pending clone claims first.
        game.dispatch_script_events(lua)?;
        let grid = game.placement_grid().ok_or_else(|| err("missing placement grid"))?;
        let Some(id) = grid.occupant(&self.config.layer, cell).map_err(|e| err(e.to_string()))? else { return Ok(false); };
        if !game.scene().resources().can_spend(&tool.resource, 1)? { return Ok(false); }
        if game.request_interaction(id, id, &tool.action)? != crate::interactions::InteractionOutcome::Accepted { return Ok(false); }
        // Accepted is only a transport result; Lua may decline without spending.
        let before = game.scene().resources().balance(&tool.resource)?.amount;
        game.dispatch_script_events(lua)?;
        let spent = game.scene().resources().balance(&tool.resource)?.amount < before;
        if spent { game.dispatch_script_events(lua)?; } // Bind/claim any newly spawned targets.
        Ok(spent)
    }
    pub fn place(&mut self, game: &mut Game, id: &str, cell: GridPosition) -> Result<ObjectId, GameError> {
        if !self.started || !self.selected.iter().any(|x| x == id) || game.scene().status() != SceneStatus::Running || self.remaining(id, game) != 0 { return Err(err("card unavailable")); }
        let item = self.cards.get(id).ok_or_else(|| err("unknown card"))?;
        if !game.scene().resources().can_spend(&item.resource, item.cost)? { return Err(err("insufficient resources")); }
        let grid = game.placement_grid().ok_or_else(|| err("missing placement grid"))?;
        let footprint = Footprint::single(cell);
        grid.can_place(&self.config.layer, footprint).map_err(|e| err(e.to_string()))?;
        // Optional authored prerequisite, e.g. a recoverable object at this cell.
        // Validate before charging resources or starting the cooldown.
        if let Some(prefix) = &item.requires_cell_state {
            let key = format!("{prefix}_{}_{}", cell.row, cell.column);
            if !game.script_value(None, &key).is_some_and(|v| !v.is_null() && v.as_bool() != Some(false)) {
                return Err(err("required cell state is missing"));
            }
        }
        let pos = grid.layout().center(cell).ok_or_else(|| err("outside grid"))?;
        let duration = item.ticks(if game.scene().tick_hz() == 30 { GameTick::Hz30 } else { GameTick::Hz60 })?;
        let object = game.spawn(id, pos)?;
        if let Err(e) = game.place_object(object, &self.config.layer, footprint) { game.despawn(object)?; return Err(e); }
        if let Err(e) = game.apply_scene_command(SceneCommand::SpendResource { key: item.resource.clone(), amount: item.cost }) { game.despawn(object)?; return Err(e); }
        self.ready_at.insert(id.into(), game.scene().ticks().saturating_add(duration)); Ok(object)
    }
}

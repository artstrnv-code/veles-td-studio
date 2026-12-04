//! Headless authoring model for the scene form. TOML remains the source of truth.
//! Unedited sections (rules, timers, flags) stay in the original table.
use super::{invalid, Inventory, SceneDocument, SceneKind};
use crate::{GameError, placement::{GridDefinition, GridLayout}, project::ProjectRuntime};
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct GridDraft {
    pub columns: i32, pub rows: i32,
    pub left: f32, pub top: f32, pub cell_width: f32, pub cell_height: f32,
    pub layers: Vec<String>,
}
impl Default for GridDraft {
    fn default() -> Self { Self { columns: 9, rows: 5, left: 0., top: 0., cell_width: 64., cell_height: 64., layers: vec!["structures".into()] } }
}
impl From<&GridDefinition> for GridDraft {
    fn from(g: &GridDefinition) -> Self { let l = &g.layout; Self { columns: l.columns(), rows: l.rows(), left: l.left(), top: l.top(), cell_width: l.cell_width(), cell_height: l.cell_height(), layers: g.layers.clone() } }
}
impl GridDraft {
    pub fn build(&self) -> Result<GridDefinition, GameError> {
        let layout = GridLayout::new(self.columns, self.rows, self.left, self.top, self.cell_width, self.cell_height).map_err(|e| invalid(e.to_string()))?;
        let grid = GridDefinition { layout, layers: self.layers.clone() };
        grid.build().map_err(|e| invalid(e.to_string()))?;
        Ok(grid)
    }
}

pub struct SceneDraft {
    original: toml::Table,
    pub document: SceneDocument,
    pub grid: Option<GridDraft>,
}
fn value<T: Serialize>(v: T) -> Result<toml::Value, GameError> { toml::Value::try_from(v).map_err(|e| invalid(e.to_string())) }
fn put<T: Serialize>(t: &mut toml::Table, key: &str, v: T) -> Result<(), GameError> { t.insert(key.into(), value(v)?); Ok(()) }
impl SceneDraft {
    pub fn parse(text: &str) -> Result<Self, GameError> {
        let document = SceneDocument::parse(text)?;
        let grid = document.source.placement.as_ref().map(GridDraft::from);
        let original = toml::from_str(text).map_err(|e| invalid(format!("scene: {e}")))?;
        Ok(Self { original, document, grid })
    }
    /// Prepare or replace an initial object. A grid placement is centered and
    /// validated against other authored placements; free objects retain X/Y.
    /// This does not consume resources or modify the live simulation.
    pub fn put_initial_object(&mut self, index: Option<usize>, mut object: crate::scenes::SceneObject) -> Result<usize, GameError> {
        let objects = &mut self.document.source.objects;
        if index.is_some_and(|i| i >= objects.len()) { return Err(invalid("unknown initial object")); }
        if object.definition.trim().is_empty() || !object.x.is_finite() || !object.y.is_finite() {
            return Err(invalid("invalid initial object"));
        }
        if let Some(layer) = &object.placement_layer {
            let grid = self.grid.as_ref().ok_or_else(|| invalid("initial placement requires a grid"))?.build()?;
            if !grid.layers.contains(layer) { return Err(invalid("unknown initial placement layer")); }
            let cell = grid.layout.cell_at(object.x, object.y).ok_or_else(|| invalid("initial placement outside grid"))?;
            if objects.iter().enumerate().any(|(i, other)| Some(i) != index && other.placement_layer.as_ref() == Some(layer)
                && grid.layout.cell_at(other.x, other.y) == Some(cell)) {
                return Err(invalid("initial placement cell is occupied"));
            }
            let center = grid.layout.center(cell).ok_or_else(|| invalid("invalid initial placement cell"))?;
            object.x = center.x; object.y = center.y;
        }
        if let Some(i) = index { objects[i] = object; Ok(i) }
        else { objects.push(object); Ok(objects.len()-1) }
    }
    /// Write only managed sections. The caller decides whether to save the draft.
    pub fn to_toml(&self) -> Result<String, GameError> {
        let d = &self.document;
        let mut t = self.original.clone();
        if t.contains_key("metadata") || !d.name.is_empty() || d.kind != SceneKind::Scene {
            let mut metadata = toml::Table::new();
            put(&mut metadata, "id", &d.source.id)?;
            put(&mut metadata, "name", &d.name)?;
            put(&mut metadata, "type", match d.kind { SceneKind::Scene => "scene", SceneKind::Level => "level", SceneKind::Map => "map" })?;
            t.remove("id"); put(&mut t, "metadata", metadata)?;
        } else { put(&mut t, "id", &d.source.id)?; }
        if let Some(grid) = &self.grid { put(&mut t, "placement", grid.build()?)?; } else { t.remove("placement"); }
        if d.source.resources.is_empty() { t.remove("resources"); } else { put(&mut t, "resources", &d.source.resources)?; }
        if d.source.objects.is_empty() { t.remove("objects"); } else { put(&mut t, "objects", &d.source.objects)?; }
        if d.source.waves.is_empty() { t.remove("waves"); } else { put(&mut t, "waves", &d.source.waves)?; }
        if d.inventory.entities.is_empty() && !d.inventory.choose && !d.inventory.shovel && d.inventory.slots.is_none() && d.inventory.layer == "structures" && d.inventory.view.is_default() { t.remove("inventory"); }
        else { put(&mut t, "inventory", &d.inventory)?; }
        if d.background.is_some() || d.background_bounds.is_some() || d.camera != Default::default() || !d.show_grid || d.projectile_visual != Default::default() || d.menu != Default::default() {
            let mut visual = toml::Table::new();
            if let Some(path) = &d.background { put(&mut visual, "background", path)?; }
            if let Some(bounds) = d.background_bounds { put(&mut visual, "background_bounds", bounds.validate()?)?; }
            if d.camera != Default::default() { put(&mut visual, "camera", d.camera.validate()?)?; }
            if !d.show_grid { put(&mut visual, "show_grid", false)?; }
            if d.projectile_visual != Default::default() { put(&mut visual, "projectile", &d.projectile_visual)?; }
            if d.menu != Default::default() { put(&mut visual, "menu", &d.menu)?; }
            put(&mut t, "visual", visual)?;
        } else { t.remove("visual"); }
        let text = toml::to_string_pretty(&t).map_err(|e| invalid(e.to_string()))?;
        SceneDocument::parse(&text)?;
        Ok(text)
    }
}
/// Validate the draft against saved project definitions using the actual runtime.
/// No simulation tick is run, and no file or live preview is modified.
pub fn validate_scene_draft(root: &Path, text: &str) -> Result<(), GameError> {
    let d = SceneDocument::parse(text)?;
    let mut runtime = ProjectRuntime::load_with_scene(root, None, false)?;
    for asset in d.background.iter().chain(d.projectile_visual.texture.iter()).chain(d.inventory.view.asset_paths()).chain(d.menu.asset_paths()) { crate::scripting::project_file(runtime.root(), asset)?; }
    runtime.game.load_scene(d.source)?;
    let cards = runtime.entities.iter().filter_map(|(id,e)| e.inventory.clone().map(|i| (id.clone(), i))).collect();
    Inventory::new(d.inventory, &cards, &runtime.game)?;
    Ok(())
}

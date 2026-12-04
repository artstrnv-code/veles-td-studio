//! Content authoring API shared by the GUI and headless hosts.
//! No editor dependency is required to load a project or use inventory.
use crate::{GameError, content::Definition, scenes::SceneSource};
use serde::Deserialize;
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

pub mod inventory;
pub mod menu;
pub use menu::MenuView;
pub mod input;
pub mod assets;
pub mod scene_edit;
pub mod field;
pub use field::{CameraView, FieldBounds};
pub mod entity_edit;
pub mod lua_reference;
pub use inventory::{Inventory, InventoryConfig, InventoryItem, InventoryDock, InventoryView, InteractionTool};
fn invalid(s: impl Into<String>) -> GameError { GameError::InvalidContent(s.into()) }
fn io(e: std::io::Error) -> GameError { invalid(e.to_string()) }
fn identifier(id: &str) -> bool { !id.is_empty() && id.len() <= 128 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentKind { Component, Entity, Scene }
impl DocumentKind {
    pub fn directory(self) -> &'static str { match self { Self::Component => "components", Self::Entity => "entities", Self::Scene => "scenes" } }
    pub fn extension(self) -> &'static str { match self { Self::Component => "lua", _ => "toml" } }
    pub fn template(self, id: &str) -> String {
        match self {
            Self::Component => "-- A reusable component: one instance per entity.\n-- Optional editor hint: -- @param amount = 25 (on its own line).\nreturn function(id, params)\n    return {\n        on_update = function(ctx)\n            -- Use engine.* commands here.\n        end\n    }\nend\n".into(),
            Self::Entity => format!("[metadata]\nid = \"{id}\"\nname = \"{id}\"\ninventory = false\n\n[stats]\nhp = 100.0\nspeed = 0.0\n\n# [components.example]\n# amount = 25\n"),
            Self::Scene => format!("[metadata]\nid = \"{id}\"\nname = \"{id}\"\ntype = \"level\"\n\n# [[objects]]\n# definition = \"example\"\n# x = 0.0\n# y = 0.0\n"),
        }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityMetadata { pub id: String, #[serde(default)] pub name: String, #[serde(default)] pub inventory: bool }
#[derive(Clone, Debug)]
pub struct ComponentSpec { pub path: PathBuf, pub params: toml::Table }
#[derive(Clone, Debug)]
pub struct EntityDocument { pub metadata: EntityMetadata, pub definition: Definition, pub components: Vec<ComponentSpec>, pub inventory: Option<InventoryItem>, pub texture: Option<PathBuf>, pub animation_profile: Option<String>, pub visual_scale: f32, pub visual_origin: [f32; 2], pub visual_visible: bool, pub click_radius: Option<f32>, pub render_layer: Option<String>, pub z_index: i32 }
fn take<T: serde::de::DeserializeOwned>(t: &mut toml::Table, key: &str) -> Result<Option<T>, GameError> {
    t.remove(key).map(|v| v.try_into().map_err(|e: toml::de::Error| invalid(format!("{key}: {e}")))).transpose()
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Visual {
    texture: Option<PathBuf>,
    animation_profile: Option<String>,
    #[serde(default = "unit_scale")] scale: f32,
    #[serde(default)] origin: [f32; 2],
    #[serde(default = "default_visible")] visible: bool,
    #[serde(default)] click_radius: Option<f32>,
    render_layer: Option<String>,
    #[serde(default)] z_index: i32,
}
fn unit_scale() -> f32 { 1.0 }
fn default_visible() -> bool { true }
impl EntityDocument {
    pub fn parse(text: &str) -> Result<Self, GameError> {
        let mut t: toml::Table = toml::from_str(text).map_err(|e| invalid(format!("entity: {e}")))?;
        let metadata: EntityMetadata = take(&mut t, "metadata")?.ok_or_else(|| invalid("missing [metadata]"))?;
        if !identifier(&metadata.id) { return Err(invalid("invalid entity id")); }
        if t.contains_key("script") || t.contains_key("id") { return Err(invalid("entity must use metadata.id and reusable components, not a standalone script")); }
        let inventory: Option<InventoryItem> = take(&mut t, "inventory")?;
        if metadata.inventory != inventory.is_some() { return Err(invalid("metadata.inventory must match presence of [inventory]")); }
        if let Some(item) = &inventory { item.validate()?; }
        let visual = take::<Visual>(&mut t, "visual")?.unwrap_or(Visual { texture: None, animation_profile: None, scale: 1.0, origin: [0.0; 2], visible: true, click_radius: None, render_layer: None, z_index: 0 });
        if !visual.scale.is_finite() || visual.scale <= 0.0 || !visual.origin.iter().all(|v| v.is_finite()) {
            return Err(invalid("visual scale must be positive and origin finite"));
        }
        if visual.click_radius.is_some_and(|r| !(0.1..=256.).contains(&r)) { return Err(invalid("invalid pointer hit radius")); }
        let component_tables: BTreeMap<String, toml::Table> = take(&mut t, "components")?.unwrap_or_default();
        let mut components = Vec::new();
        for (key, mut params) in component_tables {
            if !identifier(&key) { return Err(invalid("invalid component key")); }
            let path: PathBuf = take(&mut params, "script")?.unwrap_or_else(|| PathBuf::from(format!("components/{key}.lua")));
            if path.components().next().and_then(|p| p.as_os_str().to_str()) != Some("components") || path.extension().and_then(|p| p.to_str()) != Some("lua") { return Err(invalid("component must be a Lua file in components/")); }
            components.push(ComponentSpec { path, params });
        }
        // Keep the established definition schema rather than silently accepting misspellings.
        for key in t.keys() {
            if !["tags", "faction", "stats", "weapon", "targeting", "formulas", "rules", "formula_rules", "resistances", "level", "mastery"].contains(&key.as_str()) { return Err(invalid(format!("unknown entity field: {key}"))); }
        }
        t.insert("id".into(), toml::Value::String(metadata.id.clone()));
        let definition: Definition = toml::Value::Table(t).try_into().map_err(|e| invalid(format!("entity definition: {e}")))?;
        Ok(Self { metadata, definition, components, inventory, texture: visual.texture, animation_profile: visual.animation_profile, visual_scale: visual.scale, visual_origin: visual.origin, visual_visible: visual.visible, click_radius: visual.click_radius, render_layer: visual.render_layer, z_index: visual.z_index })
    }
}
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SceneKind { #[default] Scene, Level, Map }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SceneMetadata { id: String, #[serde(default)] name: String, #[serde(default, rename = "type")] kind: SceneKind }
#[derive(Clone, Debug)]
pub struct SceneDocument { pub source: SceneSource, pub name: String, pub kind: SceneKind, pub inventory: InventoryConfig, pub background: Option<PathBuf>, pub background_bounds: Option<FieldBounds>, pub camera: CameraView, pub show_grid: bool, pub projectile_visual: ProjectileVisual, pub menu: MenuView }
#[derive(Clone, Debug, PartialEq, Deserialize, serde::Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProjectileVisual { pub radius: f32, #[serde(skip_serializing_if = "Option::is_none")] pub texture: Option<PathBuf>, pub color: [u8; 3] }
impl Default for ProjectileVisual { fn default() -> Self { Self { radius: 4., texture: None, color: [255, 230, 40] } } }
impl ProjectileVisual {
    pub fn validate(&self) -> Result<(), GameError> {
        if !(0.1..=128.).contains(&self.radius) { return Err(invalid("invalid projectile visual radius")); } Ok(())
    }
}
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct SceneVisual { background: Option<PathBuf>, background_bounds: Option<FieldBounds>, camera: CameraView, show_grid: bool, projectile: ProjectileVisual, menu: MenuView }
impl Default for SceneVisual { fn default() -> Self { Self { background:None, background_bounds:None, camera:Default::default(), show_grid:true, projectile:Default::default(), menu:Default::default() } } }
impl SceneDocument {
    pub fn parse(text: &str) -> Result<Self, GameError> {
        let mut t: toml::Table = toml::from_str(text).map_err(|e| invalid(format!("scene: {e}")))?;
        let metadata: Option<SceneMetadata> = take(&mut t, "metadata")?;
        let (name, kind) = if let Some(m) = metadata {
            if t.contains_key("id") || !identifier(&m.id) { return Err(invalid("invalid or duplicate scene id")); }
            t.insert("id".into(), toml::Value::String(m.id)); (m.name, m.kind)
        } else { (String::new(), SceneKind::Scene) };
        let inventory: InventoryConfig = take(&mut t, "inventory")?.unwrap_or_default();
        inventory.validate()?;
        let visual = take::<SceneVisual>(&mut t, "visual")?.unwrap_or_default();
        visual.projectile.validate()?;
        visual.menu.validate()?;
        visual.camera.validate()?;
        if let Some(bounds) = visual.background_bounds { bounds.validate()?; }
        let source: SceneSource = toml::Value::Table(t).try_into().map_err(|e| invalid(format!("scene source: {e}")))?;
        Ok(Self { source, name, kind, inventory, background: visual.background, background_bounds: visual.background_bounds, camera: visual.camera, show_grid: visual.show_grid, projectile_visual: visual.projectile, menu: visual.menu })
    }
}
/// Enumerate regular project files, skipping directory symlinks and hidden files.
pub fn list_files(root: &Path, directory: &str, extension: Option<&str>) -> Result<Vec<PathBuf>, GameError> {
    let root = root.canonicalize().map_err(io)?;
    let base = root.join(directory);
    if !base.exists() { return Ok(Vec::new()); }
    if !base.canonicalize().map_err(io)?.starts_with(&root) { return Err(invalid("directory outside project")); }
    fn visit(root: &Path, dir: &Path, ext: Option<&str>, result: &mut Vec<PathBuf>) -> Result<(), GameError> {
        for entry in fs::read_dir(dir).map_err(io)? {
            let entry = entry.map_err(io)?; let ty = entry.file_type().map_err(io)?;
            if entry.file_name().to_string_lossy().starts_with('.') || ty.is_symlink() { continue; }
            let path = entry.path();
            if ty.is_dir() { visit(root, &path, ext, result)?; }
            else if ty.is_file() && ext.is_none_or(|e| path.extension().and_then(|x| x.to_str()) == Some(e)) { result.push(path.strip_prefix(root).map_err(|e| invalid(e.to_string()))?.to_owned()); }
        }
        Ok(())
    }
    let mut result = Vec::new(); visit(&root, &base, extension, &mut result)?; result.sort(); Ok(result)
}
/// Create without overwriting an existing authored document.
pub fn create_document(root: &Path, kind: DocumentKind, id: &str) -> Result<PathBuf, GameError> {
    use std::io::Write;
    if !identifier(id) { return Err(invalid("use letters, digits, underscore or hyphen for the file name")); }
    let root = root.canonicalize().map_err(io)?;
    let dir = root.join(kind.directory()); fs::create_dir_all(&dir).map_err(io)?;
    if !dir.canonicalize().map_err(io)?.starts_with(&root) { return Err(invalid("directory outside project")); }
    let relative = PathBuf::from(kind.directory()).join(format!("{id}.{}", kind.extension()));
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(root.join(&relative)).map_err(io)?;
    file.write_all(kind.template(id).as_bytes()).map_err(io)?; Ok(relative)
}
pub fn read_document(root: &Path, path: &Path) -> Result<String, GameError> {
    let root = root.canonicalize().map_err(io)?;
    crate::scripting::read_project_text(&crate::scripting::project_file(&root, path)?)
}
pub fn save_document(root: &Path, path: &Path, text: &str) -> Result<(), GameError> {
    if text.len() > 1024*1024 { return Err(invalid("document exceeds 1 MiB")); }
    let root = root.canonicalize().map_err(io)?;
    let path = crate::scripting::project_file(&root, path)?;
    fs::write(path, text).map_err(io)
}

/// Update presentation values in a draft entity document, keeping all other
/// fields. Like the inventory form, TOML serialization normalizes comments.
/// This function never writes to disk.
pub fn with_entity_visual(text: &str, scale: f32, origin: [f32;2]) -> Result<String, GameError> {
    let mut table: toml::Table = toml::from_str(text).map_err(|e| invalid(e.to_string()))?;
    let visual = table.entry("visual".to_owned()).or_insert_with(|| toml::Value::Table(toml::Table::new()));
    let visual = visual.as_table_mut().ok_or_else(|| invalid("[visual] must be a table"))?;
    visual.insert("scale".into(), toml::Value::Float(f64::from(scale)));
    visual.insert("origin".into(), toml::Value::Array(origin.iter().map(|v| toml::Value::Float(f64::from(*v))).collect()));
    let text = toml::to_string_pretty(&table).map_err(|e| invalid(e.to_string()))?;
    EntityDocument::parse(&text)?;
    Ok(text)
}

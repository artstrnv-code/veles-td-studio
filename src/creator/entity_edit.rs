//! Draft entity editing and syntax validation, independent of the desktop UI.
use super::{EntityDocument, invalid, identifier, read_document};
use crate::{GameError, content::PreparedDefinition, project::ProjectManifest};
use std::path::Path;
use toml::{Table, Value};

pub fn table_mut<'a>(table: &'a mut Table, key: &str) -> Result<&'a mut Table, GameError> {
    table.entry(key.to_owned()).or_insert_with(|| Value::Table(Table::new())).as_table_mut()
        .ok_or_else(|| invalid(format!("{key} must be a table")))
}

/// Metadata comments use TOML assignments: `-- @param amount = 25`.
/// They are optional editor hints, not executable code or runtime defaults.
pub fn component_defaults(source: &str) -> Result<Table, GameError> {
    let mut defaults = Table::new();
    for (index, line) in source.lines().enumerate() {
        if let Some(spec) = line.trim_start().strip_prefix("-- @param ") {
            let parsed: Table = toml::from_str(spec).map_err(|e| invalid(format!("line {}: {e}", index + 1)))?;
            if parsed.len() != 1 { return Err(invalid(format!("line {}: expected one parameter", index + 1))); }
            for (key, value) in parsed {
                if !identifier(&key) || key == "script" || defaults.contains_key(&key) {
                    return Err(invalid(format!("line {}: invalid or duplicate parameter {key}", index + 1)));
                }
                defaults.insert(key, value);
            }
        }
    }
    Ok(defaults)
}

/// Parse the chunk without executing it, even if it contains top-level code.
pub fn validate_lua(source: &str, name: &str) -> Result<(), GameError> {
    let lua = mlua::Lua::new();
    lua.load(source).set_name(format!("@{name}")).set_mode(mlua::chunk::ChunkMode::Text)
        .into_function().map(|_| ()).map_err(|e| crate::GameError::Script(e.to_string()))
}

pub fn add_component(table: &mut Table, key: &str, path: &Path, defaults: Table) -> Result<(), GameError> {
    if !identifier(key) || !path.starts_with("components") || path.extension().and_then(|e| e.to_str()) != Some("lua")
        || path.components().any(|p| !matches!(p, std::path::Component::Normal(_))) {
        return Err(invalid("invalid component key or path"));
    }
    let components = table_mut(table, "components")?;
    if components.contains_key(key) { return Err(invalid(format!("component key already exists: {key}"))); }
    let mut params = defaults;
    params.insert("script".into(), Value::String(path.to_string_lossy().replace('\\', "/")));
    components.insert(key.into(), Value::Table(params));
    Ok(())
}

pub fn validate_entity(root: &Path, source: &str) -> Result<EntityDocument, GameError> {
    let entity = EntityDocument::parse(source)?;
    PreparedDefinition::compile(&entity.definition)?;
    let root = root.canonicalize().map_err(super::io)?;
    for spec in &entity.components {
        let raw = read_document(&root, &spec.path)?;
        validate_lua(&raw, &spec.path.to_string_lossy())?;
    }
    for path in entity.texture.iter().chain(entity.inventory.iter().filter_map(|v| v.icon.as_ref())) {
        crate::scripting::project_file(&root, path)?;
    }
    if let Some(layer) = &entity.render_layer {
        let manifest = ProjectManifest::from_toml(&read_document(&root, Path::new("project.toml"))?)?;
        if !manifest.render_layers.contains_key(layer) { return Err(invalid(format!("unknown render layer: {layer}"))); }
    }
    if let Some(profile) = &entity.animation_profile {
        let manifest = ProjectManifest::from_toml(&read_document(&root, Path::new("project.toml"))?)?;
        let presentation = manifest.presentation.ok_or_else(|| invalid("animation profile requires project presentation"))?;
        let catalog = crate::animation_catalog::AnimationCatalog::load(&root, &read_document(&root, &presentation.animation_catalog)?).map_err(invalid)?;
        if !catalog.contains(profile) { return Err(invalid(format!("unknown animation profile: {profile}"))); }
    }
    Ok(entity)
}

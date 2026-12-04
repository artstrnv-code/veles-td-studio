//! Project manifest and headless host. Content is loaded through existing public
//! definition/scene APIs into a fresh world and Lua VM, never into a live project.
use crate::{Game, GameError, GameTick, foundation::FactionRelations,
    scripting::{LuaRuntime, project_file, read_project_text}};
use serde::Deserialize;
use std::{collections::{BTreeSet, BTreeMap}, path::{Path, PathBuf}};

pub const MANIFEST_FILE: &str = "project.toml";
pub const PROJECT_FORMAT: u32 = 1;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifest {
    pub format: u32,
    pub id: String,
    pub name: String,
    pub tick_hz: u32,
    #[serde(default)]
    pub definitions: Vec<PathBuf>,
    #[serde(default)]
    pub factions: Vec<FactionRule>,
    /// Optional for projects with a custom Rust host (e.g. the historical board).
    pub entry_scene: Option<PathBuf>,
    /// Optional project-local PAM catalog and texture atlas manifest.
    pub presentation: Option<ProjectPresentation>,
    #[serde(default)] pub render_layers: BTreeMap<String, crate::render_layers::RenderLayer>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectPresentation {
    pub animation_catalog: PathBuf,
    pub atlas: PathBuf,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactionRule {
    pub attacker: String,
    pub target: String,
    pub allowed: bool,
}

fn invalid(message: impl Into<String>) -> GameError {
    GameError::InvalidContent(message.into())
}
fn valid_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 128
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

impl ProjectManifest {
    pub fn from_toml(source: &str) -> Result<Self, GameError> {
        let manifest: Self = toml::from_str(source).map_err(|e| invalid(e.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    fn validate(&self) -> Result<(), GameError> {
        if self.format != PROJECT_FORMAT { return Err(invalid("unsupported project manifest format")); }
        if !valid_id(&self.id) || self.name.trim().is_empty() || self.name.len() > 256 {
            return Err(invalid("invalid project identity"));
        }
        self.tick()?;
        if self.render_layers.len() > 256 || self.render_layers.keys().any(|id| !valid_id(id)) { return Err(invalid("invalid render layer declarations")); }
        if self.definitions.len() > 4096 || self.factions.len() > 4096 {
            return Err(invalid("project manifest exceeds entry limit"));
        }
        let mut definitions = BTreeSet::new();
        for path in &self.definitions {
            if !definitions.insert(path) { return Err(invalid("duplicate definition path")); }
        }
        let mut pairs = BTreeSet::new();
        for rule in &self.factions {
            if !valid_id(&rule.attacker) || !valid_id(&rule.target)
                || !pairs.insert((&rule.attacker, &rule.target)) {
                return Err(invalid("invalid or duplicate faction rule"));
            }
        }
        Ok(())
    }

    pub fn tick(&self) -> Result<GameTick, GameError> {
        match self.tick_hz { 30 => Ok(GameTick::Hz30), 60 => Ok(GameTick::Hz60),
            _ => Err(invalid("tick_hz must be 30 or 60")) }
    }
}

/// Owns a single project's simulation and Lua runtime. Loading a second project
/// constructs an independent instance; failed reloads leave the old instance intact.
pub struct ProjectRuntime {
    root: PathBuf,
    pub manifest: ProjectManifest,
    pub game: Game,
    pub lua: LuaRuntime,
    pub entities: BTreeMap<String, crate::creator::EntityDocument>,
    pub scene_document: Option<crate::creator::SceneDocument>,
    pub atlas: Option<crate::visual::AtlasResolver>,
}

impl ProjectRuntime {
    pub fn load(root: impl AsRef<Path>) -> Result<Self, GameError> {
        Self::load_with_scene(root, None, true)
    }
    /// Load a selected scene (or only the definition catalog for entity preview).
    pub fn load_with_scene(root: impl AsRef<Path>, scene_override: Option<&Path>, use_entry: bool) -> Result<Self, GameError> {
        let root = root.as_ref().canonicalize().map_err(|e| invalid(format!("project root: {e}")))?;
        let manifest_file = project_file(&root, Path::new(MANIFEST_FILE))?;
        let manifest = ProjectManifest::from_toml(&read_project_text(&manifest_file)?)?;
        let mut relations = FactionRelations::default();
        for rule in &manifest.factions {
            relations.set(&rule.attacker, &rule.target, rule.allowed);
        }
        // Do not use Game::new: legacy builds may install demo faction defaults.
        let mut game = Game::with_faction_relations(manifest.tick()?, relations);
        let lua = LuaRuntime::new().map_err(|e| GameError::Script(e.to_string()))?;
        for definition in &manifest.definitions {
            lua.load_project_definition(&mut game, &root, definition)?;
        }
        let mut entities = BTreeMap::new();
        for path in crate::creator::list_files(&root, "entities", Some("toml"))? {
            let entity = crate::creator::EntityDocument::parse(&crate::creator::read_document(&root, &path)?)?;
            if let Some(layer) = &entity.render_layer { if !manifest.render_layers.contains_key(layer) { return Err(invalid(format!("unknown render layer: {layer}"))); } }
            if let Some(texture) = &entity.texture { project_file(&root, texture)?; }
            if let Some(icon) = entity.inventory.as_ref().and_then(|i| i.icon.as_ref()) { project_file(&root, icon)?; }
            game.definitions.add_definition(entity.definition.clone())?;
            lua.register_components(&entity.metadata.id, &root, &entity.components)?;
            entities.insert(entity.metadata.id.clone(), entity);
        }
        // A definition file is a factory, not a startup script. Reject queued
        // mutations at factory load rather than carrying them into the first tick.
        if !lua.take_commands()?.is_empty() {
            return Err(GameError::Script("definition factory issued commands during project load".into()));
        }
        // Load and validate project-local presentation before any scene objects spawn.
        let atlas = if let Some(presentation) = &manifest.presentation {
            let raw = read_project_text(&project_file(&root, &presentation.animation_catalog)?)?;
            let mut catalog = crate::animation_catalog::AnimationCatalog::load(&root, &raw).map_err(invalid)?;
            catalog.assign_profiles(entities.iter().filter_map(|(id, e)| e.animation_profile.as_deref().map(|p| (id.as_str(), p))))?;
            for id in catalog.definitions() {
                if game.definitions.key(id).is_none() { return Err(invalid(format!("animation for unknown definition: {id}"))); }
            }
            let raw = read_project_text(&project_file(&root, &presentation.atlas)?)?;
            let atlas = crate::visual::AtlasResolver::from_toml(&raw).map_err(invalid)?;
            for region in atlas.regions() { project_file(&root, &Path::new("assets").join(&region.texture))?; }
            game.set_spawn_animations(Some(std::sync::Arc::new(catalog)));
            Some(atlas)
        } else {
            if entities.values().any(|e| e.animation_profile.is_some()) { return Err(invalid("animation profile requires project presentation")); }
            None
        };
        let mut scene_document = None;
        if let Some(scene) = scene_override.or_else(|| if use_entry { manifest.entry_scene.as_deref() } else { None }) {
            let source = read_project_text(&project_file(&root, scene)?)?;
            let doc = crate::creator::SceneDocument::parse(&source)?;
            for asset in doc.background.iter().chain(doc.projectile_visual.texture.iter()).chain(doc.inventory.view.asset_paths()).chain(doc.menu.asset_paths()) { project_file(&root, asset)?; }
            game.load_scene(doc.source.clone())?;
            let cards = entities.iter().filter_map(|(id,e)| e.inventory.clone().map(|i| (id.clone(),i))).collect();
            crate::creator::Inventory::new(doc.inventory.clone(), &cards, &game)?;
            scene_document = Some(doc);
        }
        Ok(Self { root, manifest, game, lua, entities, scene_document, atlas })
    }

    pub fn inventory(&self) -> Result<crate::creator::Inventory, GameError> {
        let config = self.scene_document.as_ref().map(|s| s.inventory.clone()).unwrap_or_default();
        let cards = self.entities.iter().filter_map(|(id,e)| e.inventory.clone().map(|i| (id.clone(),i))).collect();
        crate::creator::Inventory::new(config, &cards, &self.game)
    }
    /// Isolated previews inherit only declared resource balances from the entry scene.
    /// No waves, scene objects, timers, inventory or win conditions are installed.
    fn prepare_preview_resources(&mut self) -> Result<(), GameError> {
        let Some(path) = &self.manifest.entry_scene else { return Ok(()); };
        let source = read_project_text(&project_file(&self.root, path)?)?;
        let doc = crate::creator::SceneDocument::parse(&source)?;
        for (key, resource) in doc.source.resources {
            if self.game.scene().resources().balance(&key).is_err() {
                self.game.apply_scene_command(crate::scenes::SceneCommand::DefineResource {
                    key, initial: resource.initial, capacity: resource.capacity,
                })?;
            }
        }
        Ok(())
    }
    /// Preview an entity in isolation, using the same spawn path as an authored level.
    pub fn preview_entity(&mut self, path: &Path) -> Result<crate::api::ObjectId, GameError> {
        if !path.starts_with("entities") || path.extension().and_then(|p| p.to_str()) != Some("toml") {
            return Err(invalid("preview requires an entity TOML file"));
        }
        let entity = crate::creator::EntityDocument::parse(&crate::creator::read_document(&self.root, path)?)?;
        self.prepare_preview_resources()?;
        self.game.spawn(&entity.metadata.id, crate::WorldPosition { x: 0., y: 0. })
    }
    /// Temporary test entity; never writes to the project.
    pub fn preview_component(&mut self, path: &Path) -> Result<(), GameError> {
        if !path.starts_with("components") || path.extension().and_then(|p| p.to_str()) != Some("lua") {
            return Err(invalid("preview requires a component Lua file"));
        }
        self.prepare_preview_resources()?;
        let id = "__component_preview";
        let definition = crate::creator::EntityDocument::parse(&crate::creator::DocumentKind::Entity.template(id))?;
        self.game.definitions.add_definition(definition.definition)?;
        self.lua.register_components(id, &self.root, &[crate::creator::ComponentSpec { path: path.to_owned(), params: toml::Table::new() }])?;
        if !self.lua.take_commands()?.is_empty() { return Err(GameError::Script("component factory issued commands during load".into())); }
        self.game.spawn(id, crate::WorldPosition { x: 0., y: 0. })?;
        Ok(())
    }
    pub fn root(&self) -> &Path { &self.root }

    /// Restart the whole authored project in a fresh VM. This is not a checkpoint
    /// restore; all runtime state is discarded only after successful loading.
    pub fn reload(&mut self) -> Result<(), GameError> {
        let mut staged = Self::load(&self.root)?;
        staged.game.set_profiling(self.game.profile_report().is_some());
        *self = staged;
        Ok(())
    }

    /// A detached view suitable for CLI or editor inspection.
    pub fn snapshot(&self) -> crate::core::RuntimeSnapshot { self.game.runtime_snapshot() }

    /// Opt into existing Lua callback quarantine; errors in core remain fatal.
    pub fn step_diagnostic(&mut self) -> Result<crate::scripting::ScriptDispatchReport, GameError> {
        self.game.step_scripted_diagnostic(&self.lua)
    }

    /// Advance a headless authored scene through the existing scripted tick API.
    pub fn step(&mut self) -> Result<(), GameError> {
        self.game.step_scripted(&self.lua)
    }
}

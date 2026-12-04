//! Project-local, data-driven PAM animation catalog for *any* game object.
//! Asset preparation is offline; simulation ticks only use shared AnimationAsset values.
use crate::{
    animation::{AnimationAsset, FrameEvent},
    api::{GameError, ObjectId},
    core::Game,
    pam_import::import_pam_json,
};
use serde::Deserialize;
use std::{collections::HashMap, fs, path::{Component, Path, PathBuf}, sync::Arc};

#[derive(Debug, Deserialize)]
struct CatalogManifest {
    #[serde(default, rename = "animation")]
    entries: Vec<AnimationEntry>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AnimationEntry {
    /// Game object definition ID (for example `base:peashooter`).
    pub definition: String,
    /// Relative path under the project directory to an already decoded PAM JSON file.
    pub pam: String,
    /// Optional PAM label for initial playback. Omit to play all frames.
    #[serde(default)]
    pub initial_clip: Option<String>,
    #[serde(default = "default_loop")]
    pub looping: bool,
    /// Logical states (idle/walk/attack/death etc) -> PAM labels.
    #[serde(default)]
    pub states: HashMap<String, String>,
    /// Optional logical-state playback rates; simulation tick frequency stays fixed.
    #[serde(default)]
    pub state_speeds: HashMap<String, f32>,
    /// Names of nested PAM sprites to suppress in the default appearance.
    /// Other objects using this PAM may choose another visibility profile.
    #[serde(default)]
    pub hidden_sprites: Vec<String>,
    /// Logical states that hold their final frame (for example "death").
    #[serde(default)]
    pub terminal_states: Vec<String>,
    /// Project-authored gameplay markers; original binary PAM remains unchanged.
    #[serde(default)]
    pub frame_events: Vec<FrameMarker>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct FrameMarker {
    pub frame: usize,
    pub name: String,
    #[serde(default)]
    pub payload: String,
}
fn default_loop() -> bool { true }

#[derive(Clone)]
struct PreparedAnimation {
    asset: Arc<AnimationAsset>,
    initial_clip: Option<String>,
    looping: bool,
    states: Vec<(String, String)>,
    state_speeds: HashMap<String, f32>,
    hidden_sprites: Vec<String>,
    terminal_states: Vec<String>,
}

/// Validated, cached PAM animations keyed by game-definition ID.
#[derive(Default)]
pub struct AnimationCatalog {
    entries: HashMap<String, PreparedAnimation>,
}

fn project_path(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let rel = Path::new(relative);
    if relative.is_empty() || rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(format!("unsafe animation path: {relative}"));
    }
    let resolved_root = root.canonicalize().map_err(|e| format!("project directory: {e}"))?;
    let resolved = resolved_root.join(rel).canonicalize()
        .map_err(|e| format!("animation file {relative}: {e}"))?;
    if !resolved.starts_with(&resolved_root) || !resolved.is_file() {
        return Err(format!("animation file outside project or not a file: {relative}"));
    }
    Ok(resolved)
}

impl AnimationCatalog {
    /// Load a TOML catalog and its PAM JSON assets. Fail atomically on any bad entry.
    pub fn load(root: &Path, manifest: &str) -> Result<Self, String> {
        let config: CatalogManifest = toml::from_str(manifest)
            .map_err(|e| format!("animation catalog TOML: {e}"))?;
        let mut entries = HashMap::new();
        for item in config.entries {
            if item.definition.trim().is_empty() {
                return Err("empty animation definition ID".into());
            }
            if entries.contains_key(&item.definition) {
                return Err(format!("duplicate animation definition: {}", item.definition));
            }
            let file = project_path(root, &item.pam)?;
            let source = fs::read_to_string(&file)
                .map_err(|e| format!("read PAM {}: {e}", item.pam))?;
            let mut asset = import_pam_json(&source)
                .map_err(|e| format!("PAM {}: {e}", item.pam))?;
            for marker in item.frame_events {
                if marker.name.trim().is_empty() {
                    return Err("empty animation event name".into());
                }
                let frame = asset.main.frames.get_mut(marker.frame)
                    .ok_or_else(|| format!("PAM {}: event frame {} outside timeline", item.pam, marker.frame))?;
                if frame.events.iter().any(|event| event.name == marker.name && event.payload == marker.payload) {
                    return Err(format!("duplicate event {} on frame {}", marker.name, marker.frame));
                }
                frame.events.push(FrameEvent { name: marker.name, payload: marker.payload });
            }
            let asset = Arc::new(asset);
            if let Some(label) = &item.initial_clip {
                if !asset.main.labels.contains_key(label) {
                    return Err(format!("PAM {} has no clip '{label}'", item.pam));
                }
            }
            // Validate profile names at load time, not after a user starts a level.
            let mut probe = crate::animation::AnimationPlayer::new(Arc::clone(&asset));
            probe.set_hidden_sprites(&item.hidden_sprites)?;
            let mut states: Vec<_> = item.states.into_iter().collect();
            states.sort();
            if !states.is_empty() {
                let mut controller = crate::animation_controller::AnimationStateController::new_with_terminal(
                    &asset, &states, &item.terminal_states,
                )?;
                controller.set_state_speeds(item.state_speeds.clone())?;
            } else if !item.terminal_states.is_empty() || !item.state_speeds.is_empty() {
                return Err("terminal_states and state_speeds require animation.states".into());
            }
            entries.insert(item.definition, PreparedAnimation {
                asset, initial_clip: item.initial_clip, looping: item.looping,
                states, state_speeds: item.state_speeds, hidden_sprites: item.hidden_sprites,
                terminal_states: item.terminal_states,
            });
        }
        Ok(Self { entries })
    }

    /// Reuse a prepared animation/profile under another definition ID.
    /// Each spawned actor still gets its own player and visibility state.
    pub fn alias(&mut self, definition: &str, source: &str) -> Result<(), GameError> {
        if definition.trim().is_empty() || self.contains(definition) {
            return Err(GameError::InvalidContent(format!("invalid animation alias '{definition}'")));
        }
        let entry = self.entries.get(source).cloned().ok_or_else(||
            GameError::InvalidContent(format!("no animation for '{source}'")))?;
        self.entries.insert(definition.to_owned(), entry);
        Ok(())
    }

    /// Resolve all profile references against the original catalog, then commit.
    /// This avoids order-dependent aliases and permits replacing an existing profile.
    pub fn assign_profiles<'a>(&mut self, profiles: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<(), GameError> {
        let mut staged = Vec::new();
        for (id, source) in profiles {
            let entry = self.entries.get(source).cloned().ok_or_else(||
                GameError::InvalidContent(format!("unknown animation profile: {source}")))?;
            staged.push((id.to_owned(), entry));
        }
        self.entries.extend(staged);
        Ok(())
    }

    pub fn len(&self) -> usize { self.entries.len() }
    pub fn definitions(&self) -> impl Iterator<Item = &str> { self.entries.keys().map(String::as_str) }
    pub fn contains(&self, definition: &str) -> bool { self.entries.contains_key(definition) }

    /// Authored default clip, if this definition selects a named segment.
    pub fn initial_clip(&self, definition: &str) -> Option<&str> {
        self.entries.get(definition)?.initial_clip.as_deref()
    }

    /// Independent authoring player using the same authored visibility and clip.
    /// No ECS object is created and no gameplay callbacks are dispatched.
    pub fn preview_player(&self, definition: &str) -> Result<crate::animation::AnimationPlayer, String> {
        let entry = self.entries.get(definition).ok_or_else(|| format!("no animation for '{definition}'"))?;
        let mut player = crate::animation::AnimationPlayer::new(Arc::clone(&entry.asset));
        if let Some(label) = &entry.initial_clip { player.play(label, entry.looping)?; }
        else { player.play_all(entry.looping); }
        player.set_hidden_sprites(&entry.hidden_sprites)?;
        if let Some(label) = &entry.initial_clip {
            if entry.states.iter().any(|(state, clip)| state == "idle" && clip == label) {
                if let Some(speed) = entry.state_speeds.get("idle") { player.set_speed(*speed)?; }
            }
        }
        Ok(player)
    }

    /// Attach an animation to an existing object. Works for any registered object.
    pub fn attach(&self, game: &mut Game, object: ObjectId, definition: &str)
        -> Result<(), GameError> {
        let entry = self.entries.get(definition).ok_or_else(||
            GameError::InvalidContent(format!("no animation for '{definition}'")))?;
        game.attach_animation(object, Arc::clone(&entry.asset))?;
        // Existing Game API owns the player; catalog only configures its start state.
        if let Some(clip) = &entry.initial_clip {
            game.play_animation(object, clip, entry.looping)?;
        } else {
            game.play_animation_all(object, entry.looping)?;
        }
        if !entry.states.is_empty() {
            game.attach_animation_controller_with_terminal(
                object, &entry.states, &entry.terminal_states,
            )?;
            game.configure_animation_state_speeds(object, entry.state_speeds.clone())?;
        }
        // Set visibility and build the draw list after selecting the initial clip.
        game.set_animation_hidden_sprites(object, &entry.hidden_sprites)?;
        Ok(())
    }

    /// Spawn an object and attach its declared animation, if one exists.
    /// A definition without animation remains a valid headless object.
    pub fn spawn(&self, game: &mut Game, definition: &str,
        position: crate::core::WorldPosition) -> Result<ObjectId, GameError> {
        let object = game.spawn(definition, position)?;
        if self.contains(definition) {
            self.attach(game, object, definition)?;
        }
        Ok(object)
    }
}

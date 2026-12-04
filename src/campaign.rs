//! Project-neutral campaign, progression and screen navigation. No GUI dependency.
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, path::{Path, PathBuf}};
use crate::{GameError, scenes::SceneStatus};
fn err(message: impl Into<String>) -> GameError { GameError::InvalidContent(message.into()) }
fn io(e: std::io::Error) -> GameError { err(e.to_string()) }
fn valid_id(s: &str) -> bool { !s.is_empty() && s.len() <= 128 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') }
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Campaign {
    pub format: u32,
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub button_art: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub button_pressed_art: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back_art: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back_pressed_art: Option<PathBuf>,
    pub worlds: Vec<World>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct World {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<WorldMap>,
    #[serde(default)] pub requires: Vec<String>,
    pub levels: Vec<Level>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub id: String,
    pub name: String,
    pub scene: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_position: Option<[f32; 2]>,
    #[serde(default)] pub requires: Vec<String>,
}
/// Optional data-driven world map. Existing campaigns without maps still load.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorldMap {
    pub size: [f32; 2],
    #[serde(default)] pub decorations: Vec<MapDecoration>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MapDecoration {
    pub image: PathBuf,
    pub center: [f32; 2],
    pub size: [f32; 2],
}
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Progress {
    pub campaign: String,
    pub completed: BTreeSet<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability { Locked, Available, Completed }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen { Main, Settings, Worlds, Levels(String), Playing { world: String, level: String } }
impl Campaign {
    pub fn load(root: &Path) -> Result<Self, GameError> {
        let data = crate::creator::read_document(root, Path::new("campaign.toml"))?;
        Self::from_toml(root, &data)
    }
    /// Parse and validate a draft using the same schema as the game host.
    pub fn from_toml(root: &Path, data: &str) -> Result<Self, GameError> {
        let campaign: Self = toml::from_str(data).map_err(|e| err(e.to_string()))?;
        campaign.validate(root)?;
        Ok(campaign)
    }
    /// Serialize a validated authored campaign without mutating the project.
    pub fn to_toml(&self, root: &Path) -> Result<String, GameError> {
        self.validate(root)?;
        toml::to_string_pretty(self).map_err(|e| err(e.to_string()))
    }
    /// All optional presentation assets, shared by the host and content validator.
    pub fn asset_paths(&self) -> impl Iterator<Item=&PathBuf> {
        self.background.iter().chain(self.logo.iter()).chain(self.button_art.iter())
            .chain(self.button_pressed_art.iter()).chain(self.back_art.iter()).chain(self.back_pressed_art.iter())
            .chain(self.worlds.iter().filter_map(|w| w.image.as_ref()))
            .chain(self.worlds.iter().filter_map(|w|w.map.as_ref()).flat_map(|m|m.decorations.iter().map(|d|&d.image)))
    }
    pub fn validate(&self, root: &Path) -> Result<(), GameError> {
        if self.format != 1 || !valid_id(&self.id) || self.title.trim().is_empty() || self.worlds.is_empty() { return Err(err("invalid campaign header")); }
        let root = root.canonicalize().map_err(io)?;
        for asset in self.asset_paths() { crate::creator::assets::asset_file(&root, asset)?; }
        let mut worlds = BTreeSet::new();
        let mut reachable: BTreeSet<String> = BTreeSet::new();
        // Prerequisites may only reference earlier levels: no cycles or deadlocks.
        for world in &self.worlds {
            if !valid_id(&world.id) || !worlds.insert(&world.id) || world.name.trim().is_empty() || world.levels.is_empty() { return Err(err("invalid or duplicate world")); }
            if world.requires.iter().any(|id| !reachable.contains(id)) { return Err(err(format!("invalid world prerequisite: {}", world.id))); }
            if let Some(map) = &world.map {
                if map.size.iter().any(|v| !v.is_finite() || *v < 160. || *v > 100_000.) {
                    return Err(err("invalid world map size"));
                }
                for d in &map.decorations {
                    if d.center.iter().any(|v| !v.is_finite()) || d.size.iter().any(|v| !v.is_finite() || *v <= 0. || *v > 100_000.) {
                        return Err(err("invalid world map decoration"));
                    }
                }
            }
            for level in &world.levels {
                if let Some(map) = &world.map {
                    let Some(pos) = level.map_position else { return Err(err("missing level map position")); };
                    if (0..2).any(|i| !pos[i].is_finite() || pos[i] < 40. || pos[i] > map.size[i] - 40.) {
                        return Err(err("level map position outside canvas"));
                    }
                }
                if !valid_id(&level.id) || reachable.contains(&level.id) || level.name.trim().is_empty() || level.requires.iter().any(|id| !reachable.contains(id)) { return Err(err(format!("invalid level or prerequisite: {}", level.id))); }
                if !level.scene.starts_with("scenes") || level.scene.extension().and_then(|x| x.to_str()) != Some("toml") || level.scene.components().any(|c| !matches!(c, std::path::Component::Normal(_))) { return Err(err("invalid scene path")); }
                let file = root.join(&level.scene).canonicalize().map_err(io)?;
                if !file.starts_with(&root) || !file.is_file() { return Err(err("scene outside project or not a file")); }
                reachable.insert(level.id.clone());
            }
        }
        Ok(())
    }
    pub fn world(&self, id: &str) -> Option<&World> { self.worlds.iter().find(|w| w.id == id) }
    pub fn level(&self, id: &str) -> Option<(&World, &Level)> { self.worlds.iter().find_map(|w| w.levels.iter().find(|l| l.id == id).map(|l| (w,l))) }
    pub fn world_open(&self, world: &World, progress: &Progress) -> bool { world.requires.iter().all(|r| progress.completed.contains(r)) }
    pub fn availability(&self, id: &str, progress: &Progress) -> Availability {
        let Some((world, level)) = self.level(id) else { return Availability::Locked; };
        if progress.completed.contains(id) { Availability::Completed }
        else if self.world_open(world, progress) && level.requires.iter().all(|r| progress.completed.contains(r)) { Availability::Available }
        else { Availability::Locked }
    }
    pub fn finish(&self, progress: &mut Progress, id: &str, result: SceneStatus) -> Result<bool, GameError> {
        if progress.campaign != self.id || self.availability(id, progress) == Availability::Locked { return Err(err("unknown or locked level")); }
        Ok(result == SceneStatus::Victory && progress.completed.insert(id.to_owned()))
    }
    pub fn load_progress(&self, root: &Path) -> Result<Progress, GameError> {
        let path = root.join(format!("campaign-progress-{}.json", self.id));
        let progress: Progress = match fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str(&raw).map_err(|e| err(e.to_string()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Progress { campaign: self.id.clone(), ..Default::default() },
            Err(e) => return Err(io(e)),
        };
        if progress.campaign != self.id || progress.completed.iter().any(|id| self.level(id).is_none()) { return Err(err("progress does not match campaign")); }
        for id in &progress.completed {
            let (w,l) = self.level(id).unwrap();
            if !self.world_open(w,&progress) || l.requires.iter().any(|r| !progress.completed.contains(r)) { return Err(err("inconsistent progress prerequisites")); }
        }
        Ok(progress)
    }
    pub fn save_progress(&self, root: &Path, progress: &Progress) -> Result<(), GameError> {
        use std::io::Write;
        if progress.campaign != self.id { return Err(err("wrong campaign progress")); }
        let path = root.join(format!("campaign-progress-{}.json", self.id));
        let temp = root.join(format!("campaign-progress-{}.{}.tmp", self.id, std::process::id()));
        let bytes = serde_json::to_vec_pretty(progress).map_err(|e| err(e.to_string()))?;
        let mut file = fs::File::create(&temp).map_err(io)?;
        file.write_all(&bytes).map_err(io)?;
        file.sync_all().map_err(io)?;
        drop(file);
        fs::rename(&temp, &path).map_err(io)
    }
}
/// The host owns a ScreenStack and may use its own rendering implementation.
#[derive(Clone, Debug)]
pub struct ScreenStack { pub current: Screen }
impl Default for ScreenStack { fn default() -> Self { Self { current: Screen::Main } } }
impl ScreenStack {
    pub fn back(&mut self) { self.current = match &self.current { Screen::Playing {world,..} => Screen::Levels(world.clone()), Screen::Levels(_) => Screen::Worlds, Screen::Worlds | Screen::Settings | Screen::Main => Screen::Main }; }
}

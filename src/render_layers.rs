//! Project-defined back-to-front order, independent of the renderer and ECS.
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RenderLayer {
    pub priority: i32,
    #[serde(default = "default_y")] pub sort_y: bool,
}
fn default_y() -> bool { true }
#[derive(Clone, Copy, Debug)]
pub struct RenderKey { priority: i32, y: f32, z: i32, id: u64 }
impl RenderKey {
    pub fn new(layer: Option<&RenderLayer>, legacy_priority: i32, y: f32, z: i32, id: u64) -> Self {
        Self { priority: layer.map_or(legacy_priority, |l| l.priority), y: if layer.is_none_or(|l| l.sort_y) { y } else { 0. }, z, id }
    }
    pub fn compare(&self, other: &Self) -> Ordering {
        self.priority.cmp(&other.priority).then_with(|| self.y.total_cmp(&other.y)).then_with(|| self.z.cmp(&other.z)).then_with(||self.id.cmp(&other.id))
    }
}

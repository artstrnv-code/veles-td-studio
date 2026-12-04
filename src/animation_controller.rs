//! Data-driven animation state machine for *any* ECS entity.
//! Game-specific labels are supplied by content; no Plant/Zombie branching.
use crate::animation::AnimationAsset;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AnimationStateController {
    clips: HashMap<String, String>,
    pub state: String,
    /// A one-shot state is held until its PAM clip stops, then resolved to motion state.
    pub one_shot: bool,
    pub moving: bool,
    terminal_states: HashSet<String>,
    #[serde(default)]
    state_speeds: HashMap<String, f32>,
}

impl AnimationStateController {
    pub(crate) fn valid(&self, asset: &AnimationAsset) -> bool {
        self.clips.contains_key("idle") && self.clips.contains_key(&self.state)
            && self.clips.values().all(|clip| asset.main.labels.contains_key(clip))
            && self.terminal_states.iter().all(|s| s != "idle" && self.clips.contains_key(s))
            && self.state_speeds.iter().all(|(s, v)| self.clips.contains_key(s) && v.is_finite() && *v > 0.0)
    }
    pub fn new(asset: &AnimationAsset, bindings: &[(String, String)]) -> Result<Self, String> {
        Self::new_with_terminal(asset, bindings, &[])
    }

    pub fn new_with_terminal(
        asset: &AnimationAsset, bindings: &[(String, String)], terminal: &[String],
    ) -> Result<Self, String> {
        let mut clips = HashMap::new();
        for (state, clip) in bindings {
            if state.trim().is_empty() || clip.trim().is_empty() {
                return Err("animation state and clip must not be empty".into());
            }
            if !asset.main.labels.contains_key(clip) {
                return Err(format!("unknown PAM clip '{clip}' for state '{state}'"));
            }
            if clips.insert(state.clone(), clip.clone()).is_some() {
                return Err(format!("duplicate animation state '{state}'"));
            }
        }
        if !clips.contains_key("idle") {
            return Err("animation controller requires an idle state".into());
        }
        let terminal_states: HashSet<String> = terminal.iter().cloned().collect();
        for name in &terminal_states {
            if !clips.contains_key(name) || name == "idle" {
                return Err(format!("invalid terminal animation state '{name}'"));
            }
        }
        Ok(Self { clips, state: "idle".into(), one_shot: false, moving: false, terminal_states, state_speeds: HashMap::new() })
    }

    /// Validate rates before changing the profile; zero would stall a one-shot forever.
    pub(crate) fn set_state_speeds(&mut self, speeds: HashMap<String, f32>) -> Result<(), String> {
        for (state, speed) in &speeds {
            if !self.clips.contains_key(state) || !speed.is_finite() || *speed <= 0.0 {
                return Err(format!("invalid animation speed for state '{state}'"));
            }
        }
        self.state_speeds = speeds;
        Ok(())
    }

    pub(crate) fn state_speed(&self, state: &str) -> Option<f32> {
        (!self.state_speeds.is_empty()).then(|| self.state_speeds.get(state).copied().unwrap_or(1.0))
    }

    pub fn is_terminal(&self) -> bool { self.terminal_states.contains(&self.state) }

    pub fn clip(&self, state: &str) -> Option<&str> {
        self.clips.get(state).map(String::as_str)
    }

    pub fn resolve_motion(&self, moving: bool) -> &str {
        if moving && self.clips.contains_key("walk") { "walk" } else { "idle" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::{FrameSnapshot, SpriteTimeline};
    use std::collections::HashMap;
    #[test]
    fn unmapped_state_fails_early() {
        let main = SpriteTimeline::new("test", 12.0, vec![FrameSnapshot::default()]).unwrap();
        let asset = AnimationAsset { images: vec![], sprites: vec![], main };
        assert!(AnimationStateController::new(&asset, &[("idle".into(), "missing".into())]).is_err());
    }
}

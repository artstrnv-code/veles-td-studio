//! Data-driven presentation of the built-in Choose, pause and result menus.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::GameError;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct MenuView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<PathBuf>,
    pub panel_color: [u8; 3],
    pub text_color: [u8; 3],
    pub button_color: [u8; 3],
    pub button_text_color: [u8; 3],
    pub title_size: f32,
    pub button_width: f32,
    pub button_height: f32,
    pub choose_title: String,
    pub start_label: String,
    pub pause_title: String,
    pub resume_label: String,
    pub restart_label: String,
    pub victory_title: String,
    pub defeat_title: String,
}
impl Default for MenuView {
    fn default() -> Self {
        Self { background: None, panel_color: [34,39,46], text_color: [245,245,245],
            button_color: [55,100,65], button_text_color: [255,255,255],
            title_size: 30., button_width: 180., button_height: 42.,
            choose_title: "Choose your plants".into(), start_label: "Start".into(),
            pause_title: "Paused".into(), resume_label: "Resume".into(),
            restart_label: "Restart".into(), victory_title: "Victory!".into(), defeat_title: "Defeat".into() }
    }
}
impl MenuView {
    pub fn validate(&self) -> Result<(), GameError> {
        if !(12. ..=72.).contains(&self.title_size) || !(60. ..=500.).contains(&self.button_width)
            || !(24. ..=120.).contains(&self.button_height) {
            return Err(super::invalid("invalid menu dimensions"));
        }
        for label in [&self.choose_title, &self.start_label, &self.pause_title, &self.resume_label,
                      &self.restart_label, &self.victory_title, &self.defeat_title] {
            if label.trim().is_empty() || label.chars().count() > 128 || label.contains('\r') || label.contains('\n') {
                return Err(super::invalid("menu labels must contain 1–128 characters on one line"));
            }
        }
        Ok(())
    }
    pub fn asset_paths(&self) -> impl Iterator<Item=&PathBuf> { self.background.iter() }
}

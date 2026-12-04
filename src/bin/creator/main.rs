//! Desktop Creator host. Preview uses a separate process of the same executable.
use eframe::egui;
use std::path::PathBuf;
mod editor;
mod runtime_texture;
mod build_window;
mod package_window;
mod campaign_host;
mod scroll_list;
mod scroll_canvas;
mod preview;
mod pam_view;
mod asset_browser;
mod animation_editor;
mod scene_editor;
mod field_editor;
mod level_layout;
mod campaign_editor;
mod layer_editor;
mod entity_editor;
mod code_editor;
mod strings;
fn main() -> eframe::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([1150., 760.]).with_min_inner_size([650., 450.]), ..Default::default() };
    if args.first().is_some_and(|a| a == "--preview") && args.len() == 3 {
        let root = PathBuf::from(&args[1]); let path = PathBuf::from(&args[2]);
        return eframe::run_native(strings::PREVIEW_TITLE, options, Box::new(move |cc| Ok(Box::new(preview::Preview::new(cc, root, path)))));
    }
    if args.first().is_some_and(|a| a == "--campaign") {
        let root = args.get(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("projects/pvz_playtest"));
        return eframe::run_native("VelesTDstudio — Game", options, Box::new(move |cc| Ok(Box::new(campaign_host::CampaignHost::new(cc,root)))));
    }
    let root = args.first().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("projects/creator_demo"));
    eframe::run_native(strings::TITLE, options, Box::new(move |cc| Ok(Box::new(editor::Editor::new(cc, root)))))
}

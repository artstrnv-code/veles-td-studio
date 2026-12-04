//! Distribution host. No editor windows or authoring modules are linked here.
#[path="../creator/runtime_texture.rs"] mod asset_browser;
#[path="../creator/campaign_host.rs"] mod campaign_host;
#[path="../creator/preview.rs"] mod preview;
#[path="../creator/pam_view.rs"] mod pam_view;
#[path="../creator/scroll_list.rs"] mod scroll_list;
#[path="../creator/scroll_canvas.rs"] mod scroll_canvas;
#[path="../creator/strings.rs"] mod strings;
use std::{path::PathBuf, time::{SystemTime, UNIX_EPOCH}};
use eframe::egui;
struct Extracted(PathBuf);
impl Drop for Extracted { fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);} }
fn run() -> Result<(),String> {
    let exe=std::env::current_exe().map_err(|e|e.to_string())?;
    let folder=exe.parent().ok_or("missing executable directory")?;
    let nonce=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
    let root=std::env::temp_dir().join(format!("veles-game-{}-{nonce}",std::process::id()));
    pvz2_engine::build_project::unpack_assets(&folder.join("game.vpak"),&root).map_err(|e|e.to_string())?;
    let extracted=Extracted(root);
    let campaign=pvz2_engine::campaign::Campaign::load(&extracted.0).map_err(|e|e.to_string())?;
    let save_root=folder.join("saves");std::fs::create_dir_all(&save_root).map_err(|e|e.to_string())?;
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1150.,760.]).with_min_inner_size([650.,450.]),..Default::default()};
    let game_root=extracted.0.clone();
    eframe::run_native(&campaign.title,options,Box::new(move|cc|Ok(Box::new(campaign_host::CampaignHost::with_save_root(cc,game_root,save_root))))).map_err(|e|e.to_string())?;
    Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("Game startup failed: {e}");std::process::exit(1);}}

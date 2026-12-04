//! Folder browser and bounded image previews. No file is overwritten by import.
use eframe::egui::{self, Vec2};
use pvz2_engine::creator::assets::{self, AssetEntry};
use std::{collections::BTreeMap, path::{Path, PathBuf}};
use super::strings as s;

pub fn is_image(path: &Path) -> bool {
    path.extension().and_then(|v|v.to_str()).is_some_and(|v| ["png","jpg","jpeg"].iter().any(|e|v.eq_ignore_ascii_case(e)))
}
pub fn is_pam(path: &Path) -> bool { path.file_name().and_then(|v|v.to_str()).is_some_and(|v|v.ends_with(".pam.json")) }

pub use super::runtime_texture::{LoadedTexture, load_texture};

pub enum Action { Open(PathBuf), Animation(PathBuf), Imported(PathBuf), FolderCreated }
pub struct Browser {
    folder: PathBuf, entries: Vec<AssetEntry>, thumbs: BTreeMap<PathBuf,Result<LoadedTexture,String>>,
    selected: Option<PathBuf>, full: Option<Result<LoadedTexture,String>>, page: usize,
    import_path: String, folder_name: String, message: Option<String>,
}
impl Default for Browser {
    fn default()->Self { Self {folder:"assets".into(),entries:vec![],thumbs:BTreeMap::new(),selected:None,full:None,page:0,import_path:String::new(),folder_name:String::new(),message:None} }
}
impl Browser {
    pub fn refresh(&mut self, root: &Path) {
        self.thumbs.clear(); self.full=None; self.selected=None; self.page=0; self.entries.clear();
        match assets::asset_entries(root,&self.folder) {
            Ok(entries)=>{self.entries=entries;self.message=None;},
            Err(e)=>{self.message=Some(e.to_string());}
        }
    }
    fn navigate(&mut self,root:&Path,path:PathBuf){self.folder=path;self.refresh(root);}
    pub fn ui(&mut self,ui:&mut egui::Ui,root:&Path)->Option<Action>{
        let mut action=None;
        ui.horizontal(|ui|{
            if ui.add_enabled(self.folder!=Path::new("assets"),egui::Button::new(s::UP)).clicked(){if let Some(parent)=self.folder.parent(){let parent=parent.to_owned();self.navigate(root,parent);}}
            ui.monospace(self.folder.display().to_string());
            if ui.button(s::REFRESH_ASSETS).clicked(){self.refresh(root);}
        });
        ui.horizontal_wrapped(|ui|{
            ui.label(s::IMPORT_PATH);ui.add(egui::TextEdit::singleline(&mut self.import_path).desired_width(250.));
            if ui.button(s::IMPORT_FILE).clicked(){
                // Windows paths copied from Explorer may be surrounded by quotes.
                let src=PathBuf::from(self.import_path.trim().trim_matches('"'));
                match assets::import_asset(root,&self.folder,&src){Ok(p)=>{self.refresh(root);self.import_path.clear();action=Some(Action::Imported(p));},Err(e)=>self.message=Some(e.to_string())}
            }
            ui.label(s::FOLDER_NAME);ui.add(egui::TextEdit::singleline(&mut self.folder_name).desired_width(100.));
            if ui.button(s::NEW_FOLDER).clicked(){match assets::create_asset_folder(root,&self.folder,&self.folder_name){Ok(_)=>{self.refresh(root);self.folder_name.clear();action=Some(Action::FolderCreated);},Err(e)=>self.message=Some(e.to_string())}}
        });
        if let Some(m)=&self.message{ui.colored_label(egui::Color32::LIGHT_RED,m);}
        const PAGE:usize=32;
        let pages=self.entries.len().div_ceil(PAGE).max(1);
        ui.horizontal(|ui|{
            if ui.add_enabled(self.page>0,egui::Button::new("<")).clicked(){self.page-=1;self.thumbs.clear();}
            ui.label(format!("{} / {}",self.page+1,pages));
            if ui.add_enabled(self.page+1<pages,egui::Button::new(">")).clicked(){self.page+=1;self.thumbs.clear();}
        });
        let mut navigate=None;let mut select=None;
        ui.horizontal_wrapped(|ui|{
            for entry in self.entries.iter().skip(self.page*PAGE).take(PAGE){
                let name=entry.path.file_name().unwrap_or_default().to_string_lossy();
                ui.vertical(|ui|{
                    let mut clicked=false;
                    if !entry.directory && is_image(&entry.path){
                        let t=self.thumbs.entry(entry.path.clone()).or_insert_with(||load_texture(ui.ctx(),root,&entry.path,true));
                        if let Ok(t)=t{let size=t.size_vec2();let scale=(64./size.x).min(52./size.y);clicked=ui.add(egui::Image::new((t.id(),size*scale)).sense(egui::Sense::click())).clicked();}
                    }
                    if entry.directory{clicked|=ui.button(format!("[{}]",name)).clicked();}else{clicked|=ui.selectable_label(self.selected.as_ref()==Some(&entry.path),name).clicked();}
                    if clicked{if entry.directory{navigate=Some(entry.path.clone());}else{select=Some(entry.path.clone());}}
                });
            }
        });
        if let Some(path)=navigate{self.navigate(root,path);}
        if let Some(path)=select{self.selected=Some(path);self.full=None;}
        if let Some(path)=&self.selected{
            ui.separator();ui.monospace(path.display().to_string());
            if ui.button(s::COPY_PATH).clicked(){ui.ctx().copy_text(path.to_string_lossy().replace('\\',"/"));}
            if is_pam(path){if ui.button(s::ANIMATIONS).clicked(){action=Some(Action::Animation(path.clone()));}}
            else if path.extension().and_then(|v|v.to_str())==Some("toml"){if ui.button(s::OPEN_SOURCE).clicked(){action=Some(Action::Open(path.clone()));}}
            if is_image(path){
                let texture=self.full.get_or_insert_with(||load_texture(ui.ctx(),root,path,false));
                match texture{Ok(t)=>{let size=t.size_vec2();ui.label(format!("{} × {} px",t.source_size[0],t.source_size[1]));let factor=(ui.available_width().max(1.)/size.x).min(400./size.y).min(1.);ui.image((t.id(),Vec2::new(size.x*factor,size.y*factor)));},Err(e)=>{ui.colored_label(egui::Color32::LIGHT_RED,e.as_str());}}
            }
        }
        action
    }
}

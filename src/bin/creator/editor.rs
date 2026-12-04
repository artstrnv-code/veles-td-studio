use eframe::egui::{self, ScrollArea, TextEdit};
use pvz2_engine::{creator::{self, DocumentKind, EntityDocument}, project::ProjectManifest};
use std::{path::{Path, PathBuf}, process::{Child, Command}};
use super::{entity_editor::EntityEditor, code_editor, scene_editor::SceneEditor, strings as s, asset_browser::{Browser, Action}, animation_editor::{AnimationEditor, VisualEdit}};
struct Tab { path: PathBuf, text: String, saved: String }
impl Tab { fn dirty(&self) -> bool { self.text != self.saved } }
pub struct Editor {
    build: super::build_window::BuildWindow,
    package: super::package_window::PackageWindow,
    root: Option<PathBuf>, root_input: String, manifest: String,
    components: Vec<PathBuf>, entities: Vec<PathBuf>, scenes: Vec<PathBuf>, browser: Browser, animation: Option<AnimationEditor>, scene_editor: Option<SceneEditor>, entity_editor: Option<EntityEditor>, api_open: bool, api_query: String,
    campaign_editor: Option<super::campaign_editor::CampaignEditor>, layer_editor: Option<super::layer_editor::LayerEditor>,
    tabs: Vec<Tab>, active: Option<usize>, console: Vec<String>, show_console: bool,
    create: Option<DocumentKind>, new_id: String, inventory: bool, previews: Vec<Child>,
}
impl Editor {
    pub fn new(_: &eframe::CreationContext<'_>, root: PathBuf) -> Self {
        let mut app = Self { build: Default::default(), package: Default::default(), root: None, root_input: root.to_string_lossy().into(), manifest: String::new(), components: vec![], entities: vec![], scenes: vec![], browser: Browser::default(), animation: None, scene_editor: None, entity_editor: None, api_open:false, api_query:String::new(), campaign_editor:None, layer_editor:None, tabs: vec![], active: None, console: vec![], show_console: false, create: None, new_id: String::new(), inventory: false, previews: vec![] };
        if root.extension().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("vproj")){app.package.import_file(&root);}else{app.open_project();} app
    }
    fn log(&mut self, message: impl Into<String>) { self.console.push(message.into()); if self.console.len()>300 { self.console.remove(0); } }
    fn open_project(&mut self) {
        if self.scene_editor.is_some() || self.entity_editor.is_some() || self.campaign_editor.is_some() || self.layer_editor.is_some() { self.log("Apply or close the open form before switching projects."); self.show_console=true; return; }
        if self.tabs.iter().any(Tab::dirty) { self.log("Save or revert all modified tabs before switching project."); return; }
        let candidate=PathBuf::from(&self.root_input);
        if candidate.extension().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("vproj")){if self.package_ready(){self.package.import_file(&candidate);}else{self.log("Apply or close open forms first.");self.show_console=true;}return;}
        let result = (|| -> Result<_, String> {
            let root = PathBuf::from(&self.root_input).canonicalize().map_err(|e|e.to_string())?;
            let raw = creator::read_document(&root, Path::new("project.toml")).map_err(|e| e.to_string())?;
            let manifest = ProjectManifest::from_toml(&raw).map_err(|e| e.to_string())?;
            Ok((root, manifest.name))
        })();
        match result { Ok((root,name)) => { self.root=Some(root); self.manifest=name; self.tabs.clear(); self.active=None; self.browser=Browser::default(); self.animation=None; self.scene_editor=None; self.entity_editor=None; self.refresh(); self.log("Project opened."); }, Err(e)=>self.log(e) }
    }
    fn package_ready(&self)->bool {self.scene_editor.is_none() && self.entity_editor.is_none() && self.campaign_editor.is_none() && self.layer_editor.is_none() && self.animation.is_none()}
    fn open_package(&mut self,mode:super::package_window::Mode) {
        use super::package_window::Mode;
        if mode!=Mode::Verify {
            if !self.package_ready(){self.log("Apply or close open forms first.");self.show_console=true;return;}
            if mode==Mode::Export {for i in 0..self.tabs.len(){if self.tabs[i].dirty() && !self.save(i){self.show_console=true;return;}}}
            else if self.tabs.iter().any(Tab::dirty){self.log("Save or revert modified tabs before importing.");self.show_console=true;return;}
        }
        self.package.open(mode,self.root.as_deref());
    }
    fn refresh(&mut self) {
        let Some(root)=self.root.clone() else{return;};
        let result = (|| -> Result<_, pvz2_engine::GameError> { Ok((creator::list_files(&root,"components",Some("lua"))?,creator::list_files(&root,"entities",Some("toml"))?,creator::list_files(&root,"scenes",Some("toml"))?)) })();
        match result { Ok((c,e,sc))=>{self.components=c;self.entities=e;self.scenes=sc;self.browser.refresh(&root);},Err(e)=>self.log(e.to_string()) }
    }
    fn open(&mut self, path: PathBuf) {
        self.inventory=false;
        if let Some(i)=self.tabs.iter().position(|t|t.path==path) { self.active=Some(i); return; }
        let Some(root)=&self.root else{return;};
        match creator::read_document(root,&path) { Ok(text)=>{ self.tabs.push(Tab{path,text:text.clone(),saved:text});self.active=Some(self.tabs.len()-1); },Err(e)=>self.log(e.to_string()) }
    }
    fn save(&mut self, i: usize) -> bool {
        let Some(root)=&self.root else{return false;}; let tab=&mut self.tabs[i];
        // Allow saving incomplete code; Preview performs the full runtime validation.
        match creator::save_document(root,&tab.path,&tab.text) { Ok(())=>{tab.saved=tab.text.clone();self.log("Saved.");true},Err(e)=>{self.log(e.to_string());false} }
    }
    fn launch_campaign(&mut self) {
        if self.tabs.iter().any(Tab::dirty) { self.log("Save modified tabs before launching campaign."); return; }
        let Some(root)=&self.root else{return;};
        match std::env::current_exe().and_then(|exe|Command::new(exe).arg("--campaign").arg(root).spawn()) {
            Ok(child)=>{self.previews.push(child);self.log("Campaign started.");},Err(e)=>self.log(e.to_string()),
        }
    }
    fn launch(&mut self) {
        if self.tabs.iter().any(Tab::dirty) {self.log("Save all modified tabs before Preview.");self.show_console=true;return;}
        let Some(root)=&self.root else{return;};
        let Some(i)=self.active else{self.log("Open a component, entity or scene first.");return;};
        let path=&self.tabs[i].path;
        if !["components","entities","scenes"].iter().any(|d|path.starts_with(*d)) { self.log("Select a component, entity or scene for preview.");return; }
        match std::env::current_exe().and_then(|exe|Command::new(exe).arg("--preview").arg(root).arg(path).spawn()) {
            Ok(child)=>{self.previews.push(child);self.log("Preview process started.");},Err(e)=>self.log(e.to_string())
        }
    }
    fn open_animations(&mut self, ctx:&egui::Context, raw:Option<PathBuf>) {
        let Some(root)=&self.root else{return;};
        let path=self.active.map(|i|self.tabs[i].path.as_path());
        match AnimationEditor::new(ctx,root,path,raw){Ok(a)=>self.animation=Some(a),Err(e)=>{self.log(e);self.show_console=true;}}
    }
    fn apply_visual(&mut self, edit:VisualEdit){
        self.open(edit.path.clone());
        let Some(i)=self.active else{return;};
        if self.tabs[i].path!=edit.path{return;}
        match creator::with_entity_visual(&self.tabs[i].text,edit.scale,edit.origin){
            Ok(text)=>{self.tabs[i].text=text;self.log("Visual settings applied to tab. Save to persist.");},
            Err(e)=>{self.log(e.to_string());self.show_console=true;}
        }
    }

    fn open_entity_editor(&mut self) {
        let (Some(root),Some(i))=(&self.root,self.active) else{return;};
        let tab=&self.tabs[i];
        match EntityEditor::new(root,tab.path.clone(),tab.text.clone()) {
            Ok(form)=>self.entity_editor=Some(form),Err(e)=>{self.log(e);self.show_console=true;}
        }
    }
    fn validate_active(&mut self) {
        let Some(i)=self.active else{return;};
        let tab=&self.tabs[i];
        let result=code_editor::validate(&tab.path,&tab.text).and_then(|()| {
            if tab.path.starts_with("entities") { if let Some(root)=&self.root { creator::entity_edit::validate_entity(root,&tab.text).map_err(|e|e.to_string())?; } }
            else if tab.path.starts_with("scenes") { creator::SceneDocument::parse(&tab.text).map_err(|e|e.to_string())?; }
            Ok(())
        });
        match result{Ok(())=>self.log("Validation passed. No code executed."),Err(e)=>self.log(format!("{}: {e}",self.tabs[i].path.display()))}
        self.show_console=true;
    }
    fn apply_entity_edit(&mut self,path:PathBuf,original:String,text:String){
        if let Some(tab)=self.tabs.iter_mut().find(|t|t.path==path && t.text==original){tab.text=text;self.log("Entity draft applied. Save to persist.");}
        else{self.log("Entity tab changed or closed; reopen the form to avoid overwriting edits.");self.show_console=true;}
    }
    fn open_campaign_editor(&mut self) {
        self.open("campaign.toml".into());
        let Some(root)=self.root.as_ref() else{return;};
        let Some(tab)=self.tabs.iter().find(|t|t.path==Path::new("campaign.toml")) else{return;};
        match super::campaign_editor::CampaignEditor::new(root,tab.text.clone()) {
            Ok(editor)=>self.campaign_editor=Some(editor),Err(e)=>{self.log(e);self.show_console=true;}
        }
    }
    fn open_layer_editor(&mut self) {
        self.open("project.toml".into());
        let Some(tab)=self.tabs.iter().find(|t|t.path==Path::new("project.toml")) else{return;};
        match super::layer_editor::LayerEditor::new(tab.text.clone()) {
            Ok(editor)=>self.layer_editor=Some(editor),Err(e)=>{self.log(e);self.show_console=true;}
        }
    }
    fn open_scene_editor(&mut self, waves: bool) {
        let Some(root)=self.root.as_ref() else{return;};
        let Some(i)=self.active else{return;};
        let tab=&self.tabs[i];
        if !tab.path.starts_with("scenes"){return;}
        let mut definitions=Vec::new(); let mut cards=Vec::new();
        // Offer the saved definitions; the runtime validator is authoritative.
        for path in &self.entities {
            if let Ok(doc)=creator::read_document(root,path).and_then(|text|EntityDocument::parse(&text)) {
                if doc.inventory.is_some(){cards.push(doc.metadata.id.clone());}
                definitions.push(doc.metadata.id);
            }
        }
        let mut backgrounds=creator::list_files(root,"assets",None).unwrap_or_default();
        backgrounds.retain(|p|p.extension().and_then(|e|e.to_str()).is_some_and(|e|["png","jpg","jpeg"].iter().any(|x|e.eq_ignore_ascii_case(x))));
        match SceneEditor::new(tab.path.clone(),tab.text.clone(),definitions,cards,backgrounds,waves){
            Ok(editor)=>self.scene_editor=Some(editor), Err(e)=>{self.log(e);self.show_console=true;}
        }
    }
    fn apply_scene_edit(&mut self,path:PathBuf,original:String,text:String){
        // A separate form must not overwrite source edits made after opening it.
        if let Some(tab)=self.tabs.iter_mut().find(|t|t.path==path && t.text==original){tab.text=text;self.log("Draft applied. Save to persist.");}
        else{self.log("Document tab was closed or changed; reopen the form to avoid overwriting edits.");self.show_console=true;}
    }
    fn tree(ui: &mut egui::Ui, title: &str, paths: &[PathBuf], selected: Option<&Path>) -> Option<PathBuf> {
        let mut clicked=None;
        egui::CollapsingHeader::new(title).default_open(true).show(ui, |ui| {
            for path in paths { if ui.selectable_label(selected==Some(path.as_path()),path.file_name().unwrap_or_default().to_string_lossy()).on_hover_text(path.display().to_string()).clicked() { clicked=Some(path.clone()); } }
        });clicked
    }
    fn inventory_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading(s::INVENTORY); ui.label("Inventory cards are stored in entity TOML. Edit a card to open its source.");
        let mut open=None;
        if let Some(root)=&self.root {
            for path in &self.entities {
                let parsed= self.tabs.iter().find(|t|&t.path==path).map(|t|Ok(t.text.clone())).unwrap_or_else(||creator::read_document(root,path)).and_then(|text|EntityDocument::parse(&text));
                ui.horizontal(|ui| match parsed {
                    Ok(entity)=>{ ui.label(entity.metadata.id); if let Some(item)=entity.inventory {ui.label(format!("{} {} | {} s",item.cost,item.resource,item.cooldown));}else{ui.label("Not in inventory");} if ui.button("Edit card").clicked(){open=Some(path.clone());} },
                    Err(e)=>{ui.colored_label(egui::Color32::LIGHT_RED,format!("{}: {e}",path.display()));if ui.button("Edit").clicked(){open=Some(path.clone());}}
                });
            }
        }
        if let Some(path)=open{self.open(path);}
    }
    fn card_fields(ui: &mut egui::Ui, tab: &mut Tab) {
        // This form rewrites the in-memory document on field changes. Raw source
        // remains the authority. The serializer normalizes formatting/comments.
        let Ok(mut table)=toml::from_str::<toml::Table>(&tab.text) else{return;};
        let Some(meta)=table.get("metadata").and_then(toml::Value::as_table) else{return;};
        let mut enabled=meta.get("inventory").and_then(toml::Value::as_bool).unwrap_or(false);
        let existing=table.get("inventory").and_then(toml::Value::as_table);
        let mut cost=existing.and_then(|t|t.get("cost")).and_then(toml::Value::as_integer).unwrap_or(0).max(0);
        let mut resource=existing.and_then(|t|t.get("resource")).and_then(toml::Value::as_str).unwrap_or("sun").to_owned();
        let mut cooldown=existing.and_then(|t|t.get("cooldown")).and_then(|v|v.as_float().or_else(||v.as_integer().map(|n|n as f64))).unwrap_or(0.);
        let mut icon=existing.and_then(|t|t.get("icon")).and_then(toml::Value::as_str).unwrap_or("").to_owned();
        egui::CollapsingHeader::new("Inventory card settings").show(ui,|ui| {
            let mut changed=ui.checkbox(&mut enabled,"Available in inventory").changed();
            if enabled {
                changed|=ui.horizontal(|ui|{ui.label("Cost");ui.add(egui::DragValue::new(&mut cost).range(0..=i64::MAX)).changed()}).inner;
                changed|=ui.horizontal(|ui|{ui.label("Resource");ui.text_edit_singleline(&mut resource).changed()}).inner;
                changed|=ui.horizontal(|ui|{ui.label("Cooldown (s)");ui.add(egui::DragValue::new(&mut cooldown).range(0.0..=3600.0)).changed()}).inner;
                changed|=ui.horizontal(|ui|{ui.label("Icon path");ui.text_edit_singleline(&mut icon).changed()}).inner;
            }
            if changed {
                if let Some(meta)=table.get_mut("metadata").and_then(toml::Value::as_table_mut){meta.insert("inventory".into(),toml::Value::Boolean(enabled));}
                if enabled {let mut card=toml::Table::new();card.insert("cost".into(),toml::Value::Integer(cost));card.insert("resource".into(),toml::Value::String(resource));card.insert("cooldown".into(),toml::Value::Float(cooldown));if !icon.is_empty(){card.insert("icon".into(),toml::Value::String(icon));}table.insert("inventory".into(),toml::Value::Table(card));}else{table.remove("inventory");}
                if let Ok(text)=toml::to_string_pretty(&table){tab.text=text;}
            }
            ui.small("Editing fields normalizes TOML formatting and removes comments. Save to write changes.");
        });
    }
}
impl eframe::App for Editor {
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        if self.package.visible {
            egui::CentralPanel::default().show(ctx,|ui|{ui.heading("VPROJ — Project Package");ui.label("Close the package window to return to the editor.");});
            if let Some(path)=self.package.ui(ctx){self.root_input=path.display().to_string();self.open_project();}
            ctx.request_repaint_after(std::time::Duration::from_millis(100));return;
        }
        let mut exits=Vec::new();self.previews.retain_mut(|c|match c.try_wait(){Ok(Some(status))=>{exits.push(format!("Preview exited: {status}"));false},Ok(None)=>true,Err(e)=>{exits.push(e.to_string());false}});for msg in exits{self.log(msg);}
        if ctx.input(|i|i.modifiers.command && i.key_pressed(egui::Key::S)){if let Some(i)=self.active{self.save(i);}}
        egui::TopBottomPanel::top("top").show(ctx,|ui|{
            ui.horizontal(|ui|{ui.heading(s::TITLE);ui.label(&self.manifest);});
            ui.horizontal(|ui|{ui.label("Project folder");ui.add(TextEdit::singleline(&mut self.root_input).desired_width(420.));if ui.button("Open").clicked(){self.open_project();}if ui.button("Refresh").clicked(){self.refresh();}});
            ui.horizontal_wrapped(|ui|{
                for (label,kind) in [(s::CREATE_COMPONENT,DocumentKind::Component),(s::CREATE_ENTITY,DocumentKind::Entity),(s::CREATE_SCENE,DocumentKind::Scene)] {if ui.add_enabled(self.root.is_some(),egui::Button::new(label)).clicked(){self.create=Some(kind);self.new_id.clear();}}
                if ui.button("Import Project").clicked(){self.open_package(super::package_window::Mode::Import);}
                if ui.add_enabled(self.root.is_some(),egui::Button::new("Export Project")).clicked(){self.open_package(super::package_window::Mode::Export);}
                if ui.button("Verify Package").clicked(){self.open_package(super::package_window::Mode::Verify);}
                if ui.button(s::INVENTORY).clicked(){self.inventory=true;}
                if ui.button(s::SAVE).clicked(){if let Some(i)=self.active{self.save(i);}}
                if ui.button(s::PREVIEW).clicked(){self.launch();}
                if ui.add_enabled(self.root.as_ref().is_some_and(|r|r.join("campaign.toml").is_file()),egui::Button::new("Play campaign")).clicked(){self.launch_campaign();}
                if ui.add_enabled(self.root.is_some() && !self.tabs.iter().any(Tab::dirty) && self.scene_editor.is_none() && self.entity_editor.is_none() && self.campaign_editor.is_none() && self.layer_editor.is_none(),egui::Button::new("Build Project")).on_hover_text("Save all tabs and apply or close open forms before building").clicked(){if let Some(root)=&self.root {self.build.open(root.clone());}}
                if ui.add_enabled(self.campaign_editor.is_none() && self.root.as_ref().is_some_and(|r|r.join("campaign.toml").is_file()),egui::Button::new("Campaign editor")).clicked(){self.open_campaign_editor();}
                if ui.add_enabled(self.layer_editor.is_none() && self.root.is_some(),egui::Button::new("Render layers")).clicked(){self.open_layer_editor();}
                if ui.button(s::ANIMATIONS).clicked(){self.open_animations(ctx,None);}
                let is_entity=self.entity_editor.is_none() && self.active.is_some_and(|i|self.tabs[i].path.starts_with("entities")) && !self.inventory;
                if ui.add_enabled(is_entity,egui::Button::new(s::ENTITY_SETTINGS)).clicked(){self.open_entity_editor();}
                if ui.add_enabled(self.active.is_some()&&!self.inventory,egui::Button::new(s::VALIDATE_CODE)).clicked(){self.validate_active();}
                if ui.button(s::LUA_API).clicked(){self.api_open=true;}
                let is_scene=self.scene_editor.is_none() && self.active.is_some_and(|i|self.tabs[i].path.starts_with("scenes")) && !self.inventory;
                if ui.add_enabled(is_scene,egui::Button::new(s::SCENE_SETTINGS)).clicked(){self.open_scene_editor(false);}
                if ui.add_enabled(is_scene,egui::Button::new(s::WAVES)).clicked(){self.open_scene_editor(true);}
            });
        });
        egui::SidePanel::left("project").resizable(true).default_width(220.).show(ctx,|ui|{
            ui.heading("Project");ScrollArea::vertical().show(ui,|ui|{
                let selected=self.active.map(|i|self.tabs[i].path.as_path());
                let component=Self::tree(ui,"Components",&self.components,selected);
                let entity=Self::tree(ui,"Entities",&self.entities,selected);
                let scene=Self::tree(ui,"Scenes",&self.scenes,selected);
                let path=component.or(entity).or(scene);
                if let Some(p)=path{self.open(p);}
                if ui.button("project.toml").clicked(){self.open("project.toml".into());}
                if self.root.as_ref().is_some_and(|r|r.join("campaign.toml").is_file()) && ui.button("campaign.toml").clicked(){self.open("campaign.toml".into());}
            });
        });
        egui::TopBottomPanel::bottom("assets_console").resizable(true).default_height(240.).show(ctx,|ui|{
            ui.horizontal(|ui|{ui.selectable_value(&mut self.show_console,false,s::ASSETS);ui.selectable_value(&mut self.show_console,true,s::CONSOLE);});
            let mut action=None;
            ScrollArea::vertical().show(ui,|ui|{
                if self.show_console {for msg in &self.console{ui.monospace(msg);}}
                else if let Some(root)=&self.root{action=self.browser.ui(ui,root);}
            });
            match action{
                Some(Action::Open(path))=>self.open(path),
                Some(Action::Animation(path))=>self.open_animations(ctx,Some(path)),
                Some(Action::Imported(path))=>self.log(format!("Imported {}",path.display())),
                Some(Action::FolderCreated)=>self.log("Asset folder created."),
                None=>{}
            }
        });
        egui::CentralPanel::default().show(ctx,|ui|{
            if self.inventory{ScrollArea::vertical().show(ui,|ui|self.inventory_ui(ui));return;}
            ui.horizontal_wrapped(|ui|{for(i,tab)in self.tabs.iter().enumerate(){if ui.selectable_label(self.active==Some(i),format!("{}{}",tab.path.file_name().unwrap_or_default().to_string_lossy(),if tab.dirty(){" *"}else{""})).clicked(){self.active=Some(i);self.inventory=false;}}});
            if let Some(i)=self.active{
                let mut close=false;
                ui.horizontal(|ui|{ui.label(self.tabs[i].path.display().to_string());if ui.button("Revert unsaved changes").clicked(){self.tabs[i].text=self.tabs[i].saved.clone();}if ui.add_enabled(!self.tabs[i].dirty(),egui::Button::new("Close")).clicked(){close=true;}});
                if close {self.tabs.remove(i);self.active=(!self.tabs.is_empty()).then_some(i.min(self.tabs.len().saturating_sub(1)));return;}
                let tab=&mut self.tabs[i];if tab.path.starts_with("entities"){Self::card_fields(ui,tab);}
                let lua=tab.path.extension().and_then(|p|p.to_str())==Some("lua");
                let dark=ui.visuals().dark_mode;
                let mut layouter=|ui:&egui::Ui,buffer:&str,wrap_width:f32| {
                    let mut job=code_editor::highlight(buffer,lua,dark);job.wrap.max_width=wrap_width;
                    ui.fonts(|fonts|fonts.layout_job(job))
                };
                ScrollArea::both().show(ui,|ui|{ui.add_sized([ui.available_width().max(400.),ui.available_height().max(300.)],TextEdit::multiline(&mut tab.text).code_editor().desired_width(f32::INFINITY).layouter(&mut layouter));});
            }else{ui.label("Open or create a component, entity or scene.");}
        });
        if let Some(kind)=self.create { let mut create=false;let mut cancel=false;egui::Window::new("New document").collapsible(false).resizable(false).show(ctx,|ui|{ui.label("File identifier");ui.text_edit_singleline(&mut self.new_id);ui.horizontal(|ui|{create=ui.button("Create").clicked();cancel=ui.button("Cancel").clicked();});});if cancel{self.create=None;}if create{if let Some(root)=&self.root{match creator::create_document(root,kind,&self.new_id){Ok(path)=>{self.create=None;self.refresh();self.open(path);self.log("Document created.");},Err(e)=>self.log(e.to_string())}}}}
        if let Some(animation)=&mut self.animation{
            let mut open=true;let mut edit=None;
            egui::Window::new(s::ANIMATIONS).open(&mut open).default_width(660.).vscroll(true).show(ctx,|ui|{edit=animation.ui(ui);});
            if !open{self.animation=None;}
            if let Some(edit)=edit{self.apply_visual(edit);}
        }
        if let (Some(form),Some(root))=(&mut self.scene_editor,&self.root){
            let mut open=true; let mut edit=None;
            egui::Window::new(s::SCENE_SETTINGS).open(&mut open).default_width(690.).default_height(530.).vscroll(true).show(ctx,|ui|{edit=form.ui(ui,root);});
            let apply=edit.map(|text|(form.path.clone(),form.original.clone(),text));
            if !open || apply.is_some(){self.scene_editor=None;}
            if let Some((path,original,text))=apply{self.apply_scene_edit(path,original,text);}
        }
        if let (Some(form),Some(root))=(&mut self.entity_editor,&self.root){
            let mut open=true;let mut edit=None;
            egui::Window::new(s::ENTITY_SETTINGS).open(&mut open).default_width(670.).default_height(550.).vscroll(true).show(ctx,|ui|{edit=form.ui(ui,root);});
            let apply=edit.map(|text|(form.path.clone(),form.original.clone(),text));
            if !open||apply.is_some(){self.entity_editor=None;}
            if let Some((path,original,text))=apply{self.apply_entity_edit(path,original,text);}
        }
        if let (Some(form),Some(root))=(&mut self.campaign_editor,&self.root){
            let mut open=true;let mut edit=None;
            egui::Window::new("Campaign editor").open(&mut open).default_width(900.).default_height(680.).vscroll(true).show(ctx,|ui|{edit=form.ui(ui,root);});
            let apply=edit.map(|text|(form.original.clone(),text));
            if !open||apply.is_some(){self.campaign_editor=None;}
            if let Some((original,text))=apply{self.apply_scene_edit("campaign.toml".into(),original,text);}
        }
        if let (Some(form),Some(root))=(&mut self.layer_editor,&self.root){
            let mut open=true;let mut edit=None;
            egui::Window::new("Render layers").open(&mut open).default_width(620.).vscroll(true).show(ctx,|ui|{edit=form.ui(ui,root);});
            let apply=edit.map(|text|(form.original.clone(),text));
            if !open||apply.is_some(){self.layer_editor=None;}
            if let Some((original,text))=apply{self.apply_scene_edit("project.toml".into(),original,text);}
        }
        if self.api_open {
            egui::Window::new(s::LUA_API).open(&mut self.api_open).default_width(570.).default_height(480.).vscroll(true).show(ctx,|ui|code_editor::reference_ui(ui,&mut self.api_query));
        }
        self.build.ui(ctx);
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    }
}

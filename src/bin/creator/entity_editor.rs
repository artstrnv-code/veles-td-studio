//! Entity form edits a TOML draft, never the live simulation or disk.
use eframe::egui::{self, Ui};
use pvz2_engine::{creator::{self, entity_edit::{self, table_mut}}, project::ProjectManifest};
use std::path::{Path, PathBuf};
use toml::{Table, Value};

pub struct EntityEditor {
    pub path: PathBuf,
    pub original: String,
    table: Table,
    scripts: Vec<PathBuf>,
    images: Vec<String>,
    profiles: Vec<String>,
    render_layers: Vec<String>,
    selected: Option<PathBuf>,
    component_key: String,
    param_key: String,
    param_value: String,
    target_component: String,
    error: Option<String>,
    status: String,
}
impl EntityEditor {
    pub fn new(root: &Path, path: PathBuf, original: String) -> Result<Self, String> {
        creator::EntityDocument::parse(&original).map_err(|e| e.to_string())?;
        let table: Table = toml::from_str(&original).map_err(|e| e.to_string())?;
        let scripts = creator::list_files(root,"components",Some("lua")).map_err(|e|e.to_string())?;
        let images = creator::list_files(root,"assets",None).map_err(|e|e.to_string())?.into_iter()
            .filter(|p| p.extension().and_then(|s|s.to_str()).is_some_and(|s| matches!(s.to_ascii_lowercase().as_str(), "png"|"jpg"|"jpeg")))
            .map(|p| portable(&p)).collect();
        let manifest = ProjectManifest::from_toml(&creator::read_document(root,Path::new("project.toml")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
        let render_layers=manifest.render_layers.keys().cloned().collect();
        let mut profiles = Vec::new();
        if let Some(p) = manifest.presentation {
            let raw = creator::read_document(root,&p.animation_catalog).map_err(|e|e.to_string())?;
            let catalog = pvz2_engine::animation_catalog::AnimationCatalog::load(root,&raw)?;
            profiles.extend(catalog.definitions().map(str::to_owned)); profiles.sort();
        }
        Ok(Self {path,original,table,scripts,images,profiles,render_layers,selected:None,component_key:String::new(),param_key:String::new(),param_value:String::new(),target_component:String::new(),error:None,status:String::new()})
    }
    pub fn ui(&mut self, ui: &mut Ui, root: &Path) -> Option<String> {
        ui.label(self.path.display().to_string());
        ui.small("Entity ID is kept unchanged. Rename references in source if needed.");
        if let Ok(meta) = table_mut(&mut self.table,"metadata") {
            ui.label(format!("ID: {}", meta.get("id").and_then(Value::as_str).unwrap_or("")));
            string_field(ui,meta,"name", "Name", "");
        }
        string_field(ui,&mut self.table,"faction","Faction","neutral");
        ui.separator(); ui.heading("Stats");
        if let Ok(stats)=table_mut(&mut self.table,"stats") {
            for (key,label,default) in [("hp","Health",100.0),("damage","Damage",0.0),("speed","Speed",0.0)] {number_field(ui,stats,key,label,default,0.0);}
        }
        ui.separator(); ui.heading("Presentation");
        if let Ok(visual)=table_mut(&mut self.table,"visual") {
            let mut visible = visual.get("visible").and_then(Value::as_bool).unwrap_or(true);
            if ui.checkbox(&mut visible, "Visible in preview").changed() { visual.insert("visible".into(), Value::Boolean(visible)); }
            optional_choice(ui,visual,"texture","Static texture", &self.images,"None");
            optional_choice(ui,visual,"animation_profile","PAM profile", &self.profiles,"Use catalog entry for this entity ID");
            ui.small("PAM takes precedence over static texture. Profiles reuse authored clips, markers and visibility.");
            number_field(ui,visual,"scale","Scale",1.0,0.001);
            optional_choice(ui,visual,"render_layer","Render layer",&self.render_layers,"Automatic");
            let mut z=visual.get("z_index").and_then(Value::as_integer).unwrap_or(0).clamp(i32::MIN as i64,i32::MAX as i64) as i32;
            if ui.horizontal(|ui|{ui.label("Z index");ui.add(egui::DragValue::new(&mut z)).changed()}).inner{visual.insert("z_index".into(),Value::Integer(i64::from(z)));}
            ui.small("Layer order, then Y (if enabled), then Z index. Rendering only.");
            let mut custom = visual.contains_key("click_radius");
            if ui.checkbox(&mut custom, "Custom pointer hit radius").changed() {
                if custom { visual.insert("click_radius".into(), Value::Float(25.)); }
                else { visual.remove("click_radius"); }
            }
            if custom { number_field(ui, visual, "click_radius", "Click radius (world units)", 25., 0.1); }
            ui.small("Pointer picking only; does not affect collision or damage.");
            let mut origin = [0.0;2];
            if let Some(a)=visual.get("origin").and_then(Value::as_array) {for (i,v) in a.iter().take(2).enumerate(){origin[i]=num(v).unwrap_or(0.0);}}
            let changed=ui.horizontal(|ui|{ui.label("Origin X / Y");let a=ui.add(egui::DragValue::new(&mut origin[0])).changed();let b=ui.add(egui::DragValue::new(&mut origin[1])).changed();a||b}).inner;
            if changed {visual.insert("origin".into(),Value::Array(origin.into_iter().map(Value::Float).collect()));}
        }
        ui.separator(); ui.heading("Inventory");
        let mut enabled=self.table.get("metadata").and_then(Value::as_table).and_then(|m|m.get("inventory")).and_then(Value::as_bool).unwrap_or(false);
        if ui.checkbox(&mut enabled,"Available in inventory").changed() {
            if let Ok(meta)=table_mut(&mut self.table,"metadata"){meta.insert("inventory".into(),Value::Boolean(enabled));}
            if enabled {let mut card=Table::new();card.insert("cost".into(),Value::Integer(0));card.insert("resource".into(),Value::String("sun".into()));card.insert("cooldown".into(),Value::Float(0.0));self.table.insert("inventory".into(),Value::Table(card));}
            else {self.table.remove("inventory");}
        }
        if enabled {if let Ok(card)=table_mut(&mut self.table,"inventory"){
            let mut cost=card.get("cost").and_then(Value::as_integer).unwrap_or(0);
            if ui.horizontal(|ui|{ui.label("Cost");ui.add(egui::DragValue::new(&mut cost).range(0..=i64::MAX)).changed()}).inner{card.insert("cost".into(),Value::Integer(cost));}
            string_field(ui,card,"resource","Resource","sun");number_field(ui,card,"cooldown","Cooldown (s)",0.0,0.0);
            let mut prerequisite=card.get("requires_cell_state").and_then(Value::as_str).unwrap_or("").to_owned();
            ui.horizontal(|ui| { ui.label("Required cell state prefix"); if ui.text_edit_singleline(&mut prerequisite).changed() { if prerequisite.trim().is_empty() {card.remove("requires_cell_state");} else {card.insert("requires_cell_state".into(),Value::String(prerequisite.trim().into()));} } });
            optional_choice(ui,card,"icon","Icon",&self.images,"None");
        }}
        ui.separator(); ui.heading("Lua components");
        self.component_fields(ui,root);
        ui.separator();
        ui.small("Apply updates this editor tab only. Save writes to disk. TOML formatting/comments are normalized. Preview performs full runtime checks.");
        let mut apply=false; let mut validate=false;
        ui.horizontal(|ui|{validate=ui.button("Validate entity").clicked();apply=ui.button("Apply to entity TOML").clicked();});
        if apply || validate {
            let result=(||->Result<String,String>{
                let text=toml::to_string_pretty(&self.table).map_err(|e|e.to_string())?;
                entity_edit::validate_entity(root,&text).map_err(|e|e.to_string())?;
                Ok(text)
            })();
            match result{Ok(text)=>{self.error=None;self.status="Last validation passed (schema and saved component syntax).".into();if apply{return Some(text);}},Err(e)=>{self.error=Some(e);self.status.clear();}}
        }
        if let Some(e)=&self.error{ui.colored_label(egui::Color32::LIGHT_RED,e);}
        if !self.status.is_empty(){ui.label(&self.status);}
        None
    }
    fn component_fields(&mut self,ui:&mut Ui,root:&Path) {
        let mut remove=None;
        if let Ok(components)=table_mut(&mut self.table,"components") {
            for (key,value) in components.iter_mut(){
                let Some(params)=value.as_table_mut() else{continue;};
                let script=params.get("script").and_then(Value::as_str).map(str::to_owned).unwrap_or_else(||format!("components/{key}.lua"));
                ui.push_id(key,|ui|{
                    egui::CollapsingHeader::new(format!("{key} — {script}")).default_open(true).show(ui,|ui|{
                        if ui.button("Remove component").clicked(){remove=Some(key.clone());}
                        if let Ok(raw)=creator::read_document(root,Path::new(&script)) {
                            match entity_edit::component_defaults(&raw){
                                Ok(defaults)=>{if !defaults.is_empty()&&ui.button("Add missing declared parameters").clicked(){for(k,v)in defaults{params.entry(k).or_insert(v);}}},
                                Err(e)=>{ui.colored_label(egui::Color32::LIGHT_RED,e.to_string());}
                            }
                        }
                        let mut delete=None;
                        for (name,v) in params.iter_mut(){if name=="script"{continue;}ui.push_id(name,|ui|{ui.horizontal(|ui|{ui.label(name.as_str());match v{
                            Value::String(s)=>{ui.text_edit_singleline(s);},
                            Value::Integer(n)=>{ui.add(egui::DragValue::new(n));},
                            Value::Float(n)=>{ui.add(egui::DragValue::new(n).speed(0.1));},
                            Value::Boolean(b)=>{ui.checkbox(b,"");},
                            _=>{ui.monospace(v.to_string());ui.small("Edit structured value in source");}
                        }if ui.small_button("Remove").clicked(){delete=Some(name.clone());}});});}
                        if let Some(name)=delete{params.remove(&name);}
                        if ui.button("Add parameter here").clicked(){self.target_component=key.clone();self.param_key.clear();self.param_value.clear();}
                    });
                });
            }
            if let Some(key)=remove{components.remove(&key);if self.target_component==key{self.target_component.clear();}}
            if !self.target_component.is_empty(){
                ui.group(|ui|{ui.label(format!("New parameter for {}",self.target_component));ui.text_edit_singleline(&mut self.param_key);ui.add(egui::TextEdit::singleline(&mut self.param_value).hint_text("TOML value, e.g. 25 or \"sun\""));
                    if ui.button("Insert parameter").clicked(){
                        let result=(||->Result<(),String>{
                            let key=self.param_key.trim();if key.is_empty()||key=="script"||!key.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-'){return Err("Invalid parameter name".into());}
                            let mut parsed:Table=toml::from_str(&format!("value = {}",self.param_value)).map_err(|e|e.to_string())?;
                            if parsed.len()!=1{return Err("Enter a single TOML value".into());}
                            let v=parsed.remove("value").ok_or("Missing value")?;
                            let t=components.get_mut(&self.target_component).and_then(Value::as_table_mut).ok_or("Missing component")?;
                            if t.contains_key(key){return Err("Parameter already exists".into());}t.insert(key.into(),v);Ok(())
                        })();match result{Ok(())=>{self.target_component.clear();self.error=None;},Err(e)=>self.error=Some(e)}
                    }
                    if ui.button("Cancel parameter").clicked(){self.target_component.clear();}
                });
            }
        }
        egui::ComboBox::from_id_salt("attach_script").selected_text(self.selected.as_ref().map(|p|portable(p)).unwrap_or_else(||"Choose Lua component".into())).show_ui(ui,|ui|{
            for path in &self.scripts{if ui.selectable_label(self.selected.as_ref()==Some(path),portable(path)).clicked(){self.selected=Some(path.clone());self.component_key=path.file_stem().unwrap_or_default().to_string_lossy().into_owned();}}
        });
        ui.horizontal(|ui|{ui.label("Instance key");ui.text_edit_singleline(&mut self.component_key);});
        if ui.add_enabled(self.selected.is_some(),egui::Button::new("Attach component")).clicked(){
            if let Some(path)=&self.selected{let result=creator::read_document(root,path).and_then(|raw|entity_edit::component_defaults(&raw)).and_then(|defaults|entity_edit::add_component(&mut self.table,&self.component_key,path,defaults));match result{Ok(())=>{self.error=None;self.status.clear();},Err(e)=>self.error=Some(e.to_string())}}
        }
        ui.small("For hitboxes attach collider.lua (included in Creator Demo). Width/height parameters are half extents in world units.");
    }
}
fn portable(p:&Path)->String{p.to_string_lossy().replace('\\',"/")}
fn num(v:&Value)->Option<f64>{v.as_float().or_else(||v.as_integer().map(|n|n as f64))}
fn string_field(ui:&mut Ui,t:&mut Table,key:&str,label:&str,default:&str){let mut v=t.get(key).and_then(Value::as_str).unwrap_or(default).to_owned();if ui.horizontal(|ui|{ui.label(label);ui.text_edit_singleline(&mut v).changed()}).inner{t.insert(key.into(),Value::String(v));}}
fn number_field(ui:&mut Ui,t:&mut Table,key:&str,label:&str,default:f64,min:f64){let mut v=t.get(key).and_then(num).unwrap_or(default);if ui.horizontal(|ui|{ui.label(label);ui.add(egui::DragValue::new(&mut v).range(min..=f64::MAX).speed(0.1)).changed()}).inner{t.insert(key.into(),Value::Float(v));}}
fn optional_choice(ui:&mut Ui,t:&mut Table,key:&str,label:&str,choices:&[String],none:&str){let mut selected=t.get(key).and_then(Value::as_str).map(str::to_owned);let prior=selected.clone();ui.horizontal(|ui|{ui.label(label);egui::ComboBox::from_id_salt(key).selected_text(selected.as_deref().unwrap_or(none)).show_ui(ui,|ui|{ui.selectable_value(&mut selected,None,none);for item in choices{ui.selectable_value(&mut selected,Some(item.clone()),item);}});});if selected!=prior{match selected{Some(v)=>{t.insert(key.into(),Value::String(v));},None=>{t.remove(key);}}}}

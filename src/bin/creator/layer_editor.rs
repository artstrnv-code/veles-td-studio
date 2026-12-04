//! Authoring form for project-local render layers. Preserves other manifest keys.
use eframe::egui::{self, Ui, Color32};
use pvz2_engine::{creator::{self,EntityDocument}, project::ProjectManifest, render_layers::RenderLayer};
use std::{collections::BTreeMap,path::Path};

pub struct LayerEditor { pub original:String, layers:BTreeMap<String,RenderLayer>, name:String, error:String }
impl LayerEditor {
    pub fn new(original:String)->Result<Self,String>{
        let manifest=ProjectManifest::from_toml(&original).map_err(|e|e.to_string())?;
        Ok(Self{original,layers:manifest.render_layers,name:String::new(),error:String::new()})
    }
    pub fn ui(&mut self,ui:&mut Ui,root:&Path)->Option<String>{
        ui.heading("Render layers");ui.small("Lower priority is drawn first. Y sorting is optional. Z index breaks ties within a layer. No changes to combat or occupancy.");
        let mut remove=None;
        let mut order:Vec<_>=self.layers.iter().map(|(id,l)|(l.priority,id.clone())).collect();order.sort();
        for (_,id) in order{if let Some(l)=self.layers.get_mut(&id){ui.push_id(&id,|ui|{ui.horizontal(|ui|{ui.label(&id);ui.label("Priority");ui.add(egui::DragValue::new(&mut l.priority));ui.checkbox(&mut l.sort_y,"Sort Y");if ui.button("Remove").clicked(){remove=Some(id.clone());}});});}}
        if let Some(id)=remove{self.layers.remove(&id);}
        ui.horizontal(|ui|{ui.text_edit_singleline(&mut self.name);if ui.add_enabled(!self.name.trim().is_empty()&&!self.layers.contains_key(self.name.trim()),egui::Button::new("Add layer")).clicked(){let priority=self.layers.values().map(|l|l.priority).max().unwrap_or(0).saturating_add(100);self.layers.insert(self.name.trim().into(),RenderLayer{priority,sort_y:true});self.name.clear();}});
        ui.small("Automatic entities use actors, clickable objects use overlay, projectiles use projectiles, if declared. Unassigned legacy projects retain their old Y/click ordering.");
        if ui.button("Apply layer definitions").clicked(){
            let result=(||->Result<String,String>{
                let mut t:toml::Table=toml::from_str(&self.original).map_err(|e|e.to_string())?;
                t.insert("render_layers".into(),toml::Value::try_from(&self.layers).map_err(|e|e.to_string())?);
                let text=toml::to_string_pretty(&t).map_err(|e|e.to_string())?;
                let m=ProjectManifest::from_toml(&text).map_err(|e|e.to_string())?;
                for path in creator::list_files(root,"entities",Some("toml")).map_err(|e|e.to_string())?{
                    let e=EntityDocument::parse(&creator::read_document(root,&path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
                    if let Some(layer)=e.render_layer {if !m.render_layers.contains_key(&layer){return Err(format!("Layer {layer} is used by {}",e.metadata.id));}}
                }
                Ok(text)
            })();
            match result{Ok(text)=>return Some(text),Err(e)=>self.error=e}
        }
        if !self.error.is_empty(){ui.colored_label(Color32::LIGHT_RED,&self.error);}
        None
    }
}

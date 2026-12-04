//! Scene/wave form. Changes stay in a draft until Apply, and on disk until Save.
use eframe::egui::{self, Ui};
use pvz2_engine::{creator::{SceneKind, scene_edit::{SceneDraft, GridDraft, validate_scene_draft}}, levels::{WaveSource, SpawnSource}, scenes::{SceneObject, SceneResource}};
use std::path::{Path, PathBuf};
use super::strings as s;

pub struct SceneEditor {
    pub path: PathBuf,
    pub original: String,
    draft: SceneDraft,
    definitions: Vec<String>,
    cards: Vec<String>,
    backgrounds: Vec<PathBuf>,
    waves: bool,
    resource_key: String,
    error: Option<String>,
    validated: bool,
    field: super::field_editor::FieldEditor,
    field_mode: bool,
    layout_mode: bool,
    sequence_gap: f64,
    layout: super::level_layout::LevelLayout,
}
impl SceneEditor {
    pub fn new(path: PathBuf, original: String, definitions: Vec<String>, cards: Vec<String>, backgrounds: Vec<PathBuf>, waves: bool) -> Result<Self, String> {
        let draft = SceneDraft::parse(&original).map_err(|e| e.to_string())?;
        Ok(Self { path, original, draft, definitions, cards, backgrounds, waves, resource_key: String::new(), error: None, validated: false, field: Default::default(), field_mode: false, layout_mode:false, sequence_gap:1., layout:Default::default() })
    }
    pub fn ui(&mut self, ui: &mut Ui, root: &Path) -> Option<String> {
        ui.label(self.path.display().to_string());
        ui.horizontal(|ui| {
            if ui.selectable_label(!self.waves && !self.field_mode && !self.layout_mode,s::SCENE_SETTINGS).clicked(){ self.waves=false; self.field_mode=false; self.layout_mode=false; }
            if ui.selectable_label(self.waves && !self.field_mode && !self.layout_mode,s::WAVES).clicked(){ self.waves=true; self.field_mode=false; self.layout_mode=false; }
            if ui.selectable_label(self.field_mode,"Field layout").clicked(){ self.field_mode=true; self.layout_mode=false; }
            if ui.selectable_label(self.layout_mode,"Start layout").clicked(){self.layout_mode=true;self.field_mode=false;}
        });
        ui.separator();
        if self.layout_mode { self.layout.ui(ui,root,&mut self.draft); } else if self.field_mode { self.field.ui(ui,root,&mut self.draft); } else if self.waves { self.wave_fields(ui); } else { self.scene_fields(ui); }
        ui.separator();
        ui.small(s::SCENE_APPLY_NOTE);
        if let Some(error) = &self.error { ui.colored_label(egui::Color32::RED, error); }
        if self.validated { ui.small(s::SCENE_VALID); }
        let mut apply = false;
        let mut validate = false;
        ui.horizontal(|ui| { validate = ui.button(s::VALIDATE_SCENE).clicked(); apply = ui.button(s::APPLY_SCENE).clicked(); });
        // A validation message describes only the last validation attempt.
        if validate || apply {
            self.validated = false;
            // Validate against saved project content, not a separate interpretation of TOML.
            match self.draft.to_toml().and_then(|text| { validate_scene_draft(root, &text)?; Ok(text) }) {
                Ok(text) => { self.error = None; if apply { return Some(text); } self.validated = true; },
                Err(e) => self.error = Some(e.to_string()),
            }
        }
        None
    }
    fn scene_fields(&mut self, ui: &mut Ui) {
        let d = &mut self.draft.document;
        ui.heading("Metadata");
        text_field(ui, "ID", &mut d.source.id);
        text_field(ui, "Name", &mut d.name);
        ui.horizontal(|ui| { ui.label("Type"); egui::ComboBox::from_id_salt("scene_kind").selected_text(format!("{:?}", d.kind)).show_ui(ui, |ui| {
            for (kind, name) in [(SceneKind::Scene, "Scene"), (SceneKind::Level, "Level"), (SceneKind::Map, "Map")] { ui.selectable_value(&mut d.kind, kind, name); }
        }); });
        ui.separator(); ui.heading("Presentation");
        let mut background = d.background.as_ref().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        text_field(ui, "Background path", &mut background);
        egui::ComboBox::from_id_salt("scene_background").selected_text("Choose an image from Assets").show_ui(ui, |ui| {
            if ui.selectable_label(background.is_empty(), "None").clicked() { background.clear(); }
            for path in &self.backgrounds { let name = path.to_string_lossy(); if ui.selectable_label(background.as_str() == name.as_ref(), name.as_ref()).clicked() { background = name.into_owned(); } }
        });
        d.background = (!background.is_empty()).then(|| PathBuf::from(background));
        ui.collapsing("Camera", |ui| {
            ui.horizontal(|ui| { ui.label("Zoom"); ui.add(egui::DragValue::new(&mut d.camera.zoom).range(0.5..=3.).speed(0.01)); });
            ui.horizontal(|ui| { ui.label("World offset X / Y"); for value in &mut d.camera.offset { ui.add(egui::DragValue::new(value).speed(1.)); } });
            ui.small("Presentation only; planting coordinates and damage are unchanged.");
            if ui.button("Reset camera").clicked() { d.camera = Default::default(); }
        });
        ui.collapsing("Projectile presentation", |ui| {
            ui.horizontal(|ui| { ui.label("Visual radius (world units)"); ui.add(egui::DragValue::new(&mut d.projectile_visual.radius).range(0.1..=128.).speed(0.1)); });
            image_field(ui, "Projectile texture", &mut d.projectile_visual.texture, &self.backgrounds);
            color_field(ui, "Fallback color", &mut d.projectile_visual.color);
            ui.small("Visual only: damage and collision radius are unchanged.");
        });
        ui.collapsing("Menu appearance", |ui| {
            let m = &mut d.menu;
            image_field(ui, "Choose background", &mut m.background, &self.backgrounds);
            color_field(ui, "Menu panel", &mut m.panel_color);
            color_field(ui, "Menu text", &mut m.text_color);
            color_field(ui, "Button", &mut m.button_color);
            color_field(ui, "Button text", &mut m.button_text_color);
            ui.horizontal(|ui| { ui.label("Title size"); ui.add(egui::DragValue::new(&mut m.title_size).range(12. ..=72.)); });
            ui.horizontal(|ui| { ui.label("Button width / height"); ui.add(egui::DragValue::new(&mut m.button_width).range(60. ..=500.)); ui.add(egui::DragValue::new(&mut m.button_height).range(24. ..=120.)); });
            text_field(ui, "Choose title", &mut m.choose_title);
            text_field(ui, "Start label", &mut m.start_label);
            text_field(ui, "Pause title", &mut m.pause_title);
            text_field(ui, "Resume label", &mut m.resume_label);
            text_field(ui, "Restart label", &mut m.restart_label);
            text_field(ui, "Victory title", &mut m.victory_title);
            text_field(ui, "Defeat title", &mut m.defeat_title);
            if ui.button("Reset menus").clicked() { *m = Default::default(); }
        });
        ui.separator(); ui.heading("Placement grid");
        let mut enabled = self.draft.grid.is_some();
        if ui.checkbox(&mut enabled, "Enable grid").changed() { self.draft.grid = enabled.then(GridDraft::default); }
        if let Some(g) = &mut self.draft.grid {
            ui.horizontal(|ui| { ui.label("Columns / Rows"); ui.add(egui::DragValue::new(&mut g.columns).range(1..=4096)); ui.add(egui::DragValue::new(&mut g.rows).range(1..=4096)); });
            pair(ui,"Left / Top", &mut g.left, &mut g.top);
            pair(ui,"Cell width / height", &mut g.cell_width, &mut g.cell_height);
            let mut remove = None;
            for (i, layer) in g.layers.iter_mut().enumerate() { ui.push_id(i, |ui| { ui.horizontal(|ui| { ui.text_edit_singleline(layer); if ui.button("Remove layer").clicked() { remove=Some(i); } }); }); }
            if let Some(i)=remove { g.layers.remove(i); }
            if ui.button("Add layer").clicked() { g.layers.push(String::new()); }
        }
        ui.separator(); ui.heading("Initial resources");
        let mut remove = None;
        for (key, resource) in &mut d.source.resources {
            ui.push_id(key.as_str(), |ui| { ui.horizontal(|ui| { ui.label(key.as_str()); ui.label("Initial"); ui.add(egui::DragValue::new(&mut resource.initial).range(0..=i64::MAX as u64)); ui.label("Capacity"); ui.add(egui::DragValue::new(&mut resource.capacity).range(0..=i64::MAX as u64)); if ui.button("Remove").clicked(){remove=Some(key.clone());} }); });
        }
        if let Some(key)=remove { d.source.resources.remove(&key); }
        ui.horizontal(|ui| { ui.text_edit_singleline(&mut self.resource_key); if ui.add_enabled(!self.resource_key.trim().is_empty() && !d.source.resources.contains_key(self.resource_key.trim()), egui::Button::new("Add resource")).clicked() { d.source.resources.insert(self.resource_key.trim().to_owned(), SceneResource{initial:0,capacity:100}); self.resource_key.clear(); } });
        ui.separator(); ui.heading("Inventory / Choose");
        let inv = &mut d.inventory;
        ui.checkbox(&mut inv.choose, "Choose cards before play");
        ui.checkbox(&mut inv.shovel, "Enable shovel");
        let mut limit = inv.slots.is_some();
        if ui.checkbox(&mut limit,"Limit slots").changed() { inv.slots=limit.then(|| inv.entities.len().max(1)); }
        if let Some(slots)=&mut inv.slots { ui.horizontal(|ui| { ui.label("Slots"); ui.add(egui::DragValue::new(slots).range(1..=4096)); }); }
        text_field(ui, "Placement layer", &mut inv.layer);
        ui.collapsing("Inventory appearance", |ui| {
            use pvz2_engine::creator::InventoryDock;
            let v = &mut inv.view;
            ui.horizontal(|ui| { ui.label("Dock"); ui.selectable_value(&mut v.dock, InventoryDock::Top, "Top"); ui.selectable_value(&mut v.dock, InventoryDock::Bottom, "Bottom"); });
            for (label, value, min, max) in [("Card width", &mut v.card_width, 64.,240.), ("Card height", &mut v.card_height,60.,160.), ("Icon size", &mut v.icon_size,0.,120.), ("Gap", &mut v.gap,0.,24.)] {
                ui.horizontal(|ui| { ui.label(label); ui.add(egui::DragValue::new(value).range(min..=max)); });
            }
            color_field(ui,"Panel",&mut v.panel_color); color_field(ui,"Card",&mut v.card_color);
            color_field(ui,"Selection",&mut v.selected_color); color_field(ui,"Text",&mut v.text_color);
            image_field(ui,"Card background",&mut v.card_background,&self.backgrounds);
            image_field(ui,"Shovel icon",&mut v.shovel_icon,&self.backgrounds);
            let mut enabled = v.interaction_tool.is_some();
            if ui.checkbox(&mut enabled, "Enable resource interaction tool").changed() {
                v.interaction_tool = enabled.then(Default::default);
            }
            if let Some(tool) = &mut v.interaction_tool {
                text_field(ui, "Tool label", &mut tool.label);
                text_field(ui, "Interaction action", &mut tool.action);
                text_field(ui, "Resource key", &mut tool.resource);
                image_field(ui, "Tool icon", &mut tool.icon, &self.backgrounds);
            }
            ui.checkbox(&mut v.show_name,"Show name"); ui.checkbox(&mut v.show_cost,"Show cost"); ui.checkbox(&mut v.show_cooldown,"Show cooldown");
            if ui.button("Reset appearance").clicked() { *v = Default::default(); }
        });
        let mut remove = None;
        let mut swap = None;
        let count = inv.entities.len();
        for (i, id) in inv.entities.iter_mut().enumerate() { ui.push_id(("card",i), |ui| { ui.horizontal(|ui| { definition_picker(ui, id, &self.cards); if ui.add_enabled(i>0,egui::Button::new("Up")).clicked(){swap=Some((i,i-1));} if ui.add_enabled(i+1<count,egui::Button::new("Down")).clicked(){swap=Some((i,i+1));} if ui.button("Remove").clicked(){remove=Some(i);} }); }); }
        if let Some(i)=remove {inv.entities.remove(i);} else if let Some((a,b))=swap {inv.entities.swap(a,b);}
        if ui.button("Add card").clicked(){inv.entities.push(self.cards.iter().find(|id|!inv.entities.contains(id)).cloned().unwrap_or_default());}
        ui.separator(); ui.heading("Initial objects");
        ui.small("Coordinates are world units. Objects with a placement layer occupy the grid; others are free spawns. Use Start layout to place them visually.");
        let mut remove=None;
        for (i, object) in d.source.objects.iter_mut().enumerate(){ui.push_id(("object",i),|ui|{ui.horizontal(|ui|{definition_picker(ui,&mut object.definition,&self.definitions); pair(ui,"X / Y",&mut object.x,&mut object.y);if ui.button("Remove").clicked(){remove=Some(i);}});});}
        if let Some(i)=remove{d.source.objects.remove(i);}
        if ui.button("Add object").clicked(){d.source.objects.push(SceneObject{definition:self.definitions.first().cloned().unwrap_or_default(),x:0.,y:0.,placement_layer:None});}
    }
    fn wave_fields(&mut self, ui: &mut Ui) {
        let grid=self.draft.grid.as_ref().and_then(|g|g.build().ok());
        let waves=&mut self.draft.document.source.waves;
        ui.heading(s::WAVES);
        ui.small("Each wave starts at an absolute scene time. Delay sets the first arrival of each group relative to the wave. Up/Down changes list order; Sequence assigns chronological delays using this order.");
        let mut remove_wave=None; let mut swap_wave=None; let wave_count=waves.len();
        for (i,wave) in waves.iter_mut().enumerate(){ui.push_id(("wave",i),|ui|{
            ui.group(|ui|{
                ui.horizontal(|ui|{ui.strong(format!("Wave {}",i+1));ui.label("Start (s)");ui.add(egui::DragValue::new(&mut wave.at_seconds).speed(0.1).range(0.0..=f64::MAX));if ui.add_enabled(i>0,egui::Button::new("Up")).clicked(){swap_wave=Some((i,i-1));} if ui.add_enabled(i+1<wave_count,egui::Button::new("Down")).clicked(){swap_wave=Some((i,i+1));} if ui.button("Remove wave").clicked(){remove_wave=Some(i);}});
                let mut remove_spawn=None; let mut swap_spawn=None; let spawn_count=wave.spawns.len();
                for (j,spawn) in wave.spawns.iter_mut().enumerate(){ui.push_id(j,|ui|{
                    ui.horizontal(|ui|{ui.label(format!("Spawn {}",j+1));definition_picker(ui,&mut spawn.definition,&self.definitions);if ui.add_enabled(j>0,egui::Button::new("Up")).clicked(){swap_spawn=Some((j,j-1));} if ui.add_enabled(j+1<spawn_count,egui::Button::new("Down")).clicked(){swap_spawn=Some((j,j+1));} if ui.button("Remove spawn").clicked(){remove_spawn=Some(j);}});
                    pair(ui,"X / Y",&mut spawn.x,&mut spawn.y);
                    if let Some(g)=&grid {
                        let l=&g.layout;
                        let mut row=((spawn.y-l.top())/l.cell_height()).floor().clamp(0.,(l.rows()-1) as f32) as i32;
                        ui.horizontal(|ui|{ui.label(format!("Lane (1–{})",l.rows()));let mut human=row+1;if ui.add(egui::DragValue::new(&mut human).range(1..=l.rows())).changed(){row=human-1;spawn.y=l.top()+(row as f32+0.5)*l.cell_height();}if ui.button("Snap lane").clicked(){spawn.y=l.top()+(row as f32+0.5)*l.cell_height();}if ui.button("Right edge").clicked(){spawn.x=l.right()-l.cell_width()*0.5;}});
                    }
                    ui.horizontal(|ui|{ui.label("Delay from wave (s)");ui.add(egui::DragValue::new(&mut spawn.delay_seconds).speed(0.1).range(0.0..=f64::MAX));});
                    ui.horizontal(|ui|{ui.label("Count");ui.add(egui::DragValue::new(&mut spawn.count).range(1..=10_000));ui.label("Interval (s)");ui.add(egui::DragValue::new(&mut spawn.interval_seconds).speed(0.1).range(0.0..=f64::MAX));});
                    ui.small(format!("Arrivals: {:.2}–{:.2} s",wave.at_seconds+spawn.delay_seconds,wave.at_seconds+spawn.delay_seconds+f64::from(spawn.count.saturating_sub(1))*spawn.interval_seconds));
                });}
                if let Some(j)=remove_spawn{wave.spawns.remove(j);} else if let Some((a,b))=swap_spawn{wave.spawns.swap(a,b);}
                ui.horizontal(|ui|{ui.label("Gap between groups (s)");ui.add(egui::DragValue::new(&mut self.sequence_gap).speed(0.1).range(0.0..=3600.));if ui.button("Sequence by list order").clicked(){pvz2_engine::levels::sequence_wave(wave,self.sequence_gap);}});
                if ui.button("Add spawn").clicked(){wave.spawns.push(SpawnSource{definition:self.definitions.first().cloned().unwrap_or_default(),x:0.,y:0.,count:1,interval_seconds:0.,delay_seconds:0.});}
            });
        });}
        if let Some(i)=remove_wave{waves.remove(i);} else if let Some((a,b))=swap_wave{waves.swap(a,b);}
        if ui.button("Add wave").clicked(){waves.push(WaveSource{at_seconds:0.,spawns:vec![]});}
        let count:u64=waves.iter().flat_map(|w|&w.spawns).map(|s|u64::from(s.count)).sum();
        ui.label(format!("Total scheduled objects: {count}"));
        ui.collapsing("Chronological group arrivals",|ui|{
            let mut arrivals:Vec<_>=waves.iter().enumerate().flat_map(|(i,w)|w.spawns.iter().enumerate().map(move |(j,s)|(w.at_seconds+s.delay_seconds,i,j,s))).collect();
            arrivals.sort_by(|a,b|a.0.total_cmp(&b.0).then_with(||a.1.cmp(&b.1)).then_with(||a.2.cmp(&b.2)));
            for (start,i,j,s) in arrivals {ui.label(format!("{start:.2}s | Wave {} / group {} | {} × {} | every {:.2}s",i+1,j+1,s.definition,s.count,s.interval_seconds));}
        });
    }
}
fn text_field(ui:&mut Ui,label:&str,value:&mut String){ui.horizontal(|ui|{ui.label(label);ui.text_edit_singleline(value);});}
fn pair(ui:&mut Ui,label:&str,x:&mut f32,y:&mut f32){ui.horizontal(|ui|{ui.label(label);ui.add(egui::DragValue::new(x).speed(0.5));ui.add(egui::DragValue::new(y).speed(0.5));});}
fn definition_picker(ui:&mut Ui,id:&mut String,choices:&[String]){
    ui.add(egui::TextEdit::singleline(id).desired_width(120.));
    egui::ComboBox::from_id_salt("definition").selected_text("Select entity").show_ui(ui,|ui|{for choice in choices{if ui.selectable_label(id.as_str()==choice.as_str(),choice.as_str()).clicked(){*id=choice.clone();}}});
}

fn image_field(ui: &mut Ui, label: &str, path: &mut Option<PathBuf>, choices: &[PathBuf]) {
    ui.push_id(label, |ui| {
        let mut text = path.as_ref().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        text_field(ui, label, &mut text);
        egui::ComboBox::from_id_salt("asset").selected_text("Choose image").show_ui(ui, |ui| {
            if ui.selectable_label(text.is_empty(), "None").clicked() { text.clear(); }
            for choice in choices { let name = choice.to_string_lossy(); if ui.selectable_label(text == name.as_ref(), name.as_ref()).clicked() { text = name.into_owned(); } }
        });
        *path = (!text.is_empty()).then(|| PathBuf::from(text));
    });
}
fn color_field(ui: &mut Ui, label: &str, color: &mut [u8;3]) {
    ui.horizontal(|ui| { ui.label(label); ui.color_edit_button_srgb(color); });
}

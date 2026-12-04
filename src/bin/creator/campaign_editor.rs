//! Authoring host for the same campaign schema and ScrollCanvas as the game.
//! No changes are written until Apply followed by the normal document Save.
use eframe::egui::{self, Ui, Vec2, Pos2, Rect, Color32, Stroke, StrokeKind, Align2, FontId};
use pvz2_engine::{campaign::{Campaign, World, Level, WorldMap, MapDecoration}, creator, ui_canvas::{CanvasView, CanvasItem, ScrollCanvas, hit_test}};
use std::{collections::BTreeMap, path::{Path, PathBuf}};
use super::asset_browser::{LoadedTexture, load_texture, is_image};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Selection { Level(usize), Decoration(usize) }
pub struct CampaignEditor {
    pub original: String,
    draft: Campaign,
    scenes: Vec<PathBuf>, images: Vec<PathBuf>,
    world: usize, selected: Option<Selection>,
    view: ScrollCanvas, zoom: f32, pan_mode: bool, drag_item: Option<Selection>,
    textures: BTreeMap<PathBuf, Result<LoadedTexture,String>>,
    error: String,
}
fn path_choice(ui:&mut Ui, key:&str, current:&mut PathBuf, paths:&[PathBuf]) {
    egui::ComboBox::from_id_salt(key).selected_text(current.display().to_string()).width(300.).show_ui(ui,|ui|{
        for p in paths {ui.selectable_value(current,p.clone(),p.display().to_string());}
    });
}
fn optional_path(ui:&mut Ui,key:&str,current:&mut Option<PathBuf>,paths:&[PathBuf]) {
    egui::ComboBox::from_id_salt(key).selected_text(current.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||"None".into())).width(300.).show_ui(ui,|ui|{
        ui.selectable_value(current,None,"None");for p in paths {ui.selectable_value(current,Some(p.clone()),p.display().to_string());}
    });
}
fn text(ui:&mut Ui,label:&str,v:&mut String){ui.horizontal(|ui|{ui.label(label);ui.text_edit_singleline(v);});}
fn prerequisites(ui:&mut Ui, v:&mut Vec<String>) {
    ui.collapsing(format!("Prerequisites ({})",v.len()),|ui| {
        let mut remove=None;
        for (i,id) in v.iter_mut().enumerate(){ui.push_id(i,|ui|{
            ui.horizontal(|ui|{ui.label("Level ID");ui.text_edit_singleline(id);if ui.button("Remove").clicked(){remove=Some(i);}});
        });}
        if let Some(i)=remove{v.remove(i);}
        if ui.button("Add prerequisite").clicked(){v.push(String::new());}
    });
}
fn coords(ui:&mut Ui,label:&str,p:&mut [f32;2],min:f32,max:f32) {
    ui.horizontal(|ui|{ui.label(label);for v in p {ui.add(egui::DragValue::new(v).range(min..=max).speed(1.));}});
}
fn unique(prefix:&str,used:impl Fn(&str)->bool)->String {
    for i in 1..=100_000 {let id=format!("{prefix}_{i}");if !used(&id){return id;}}
    unreachable!("editor content exceeds practical limits")
}
impl CampaignEditor {
    pub fn new(root:&Path, original:String)->Result<Self,String>{
        let draft=Campaign::from_toml(root,&original).map_err(|e|e.to_string())?;
        let scenes=creator::list_files(root,"scenes",Some("toml")).map_err(|e|e.to_string())?;
        let images=creator::list_files(root,"assets",None).map_err(|e|e.to_string())?.into_iter().filter(|p|is_image(p)).collect();
        Ok(Self{original,draft,scenes,images,world:0,selected:None,view:Default::default(),zoom:0.65,pan_mode:false,drag_item:None,textures:BTreeMap::new(),error:String::new()})
    }
    fn reset_selection(&mut self){self.selected=None;self.drag_item=None;self.view=Default::default();}
    pub fn ui(&mut self,ui:&mut Ui,root:&Path)->Option<String>{
        ui.heading("Campaign editor");
        text(ui,"Campaign title",&mut self.draft.title);
        ui.small("World and level IDs are stable save keys. Prerequisites may reference earlier levels only.");
        ui.collapsing("Menu art",|ui| {
            for (label,path) in [("Background",&mut self.draft.background),("Logo",&mut self.draft.logo),("Button",&mut self.draft.button_art),("Pressed button",&mut self.draft.button_pressed_art),("Back",&mut self.draft.back_art),("Pressed back",&mut self.draft.back_pressed_art)] {
                ui.horizontal(|ui|{ui.label(label);optional_path(ui,label,path,&self.images);});
            }
        });
        ui.separator();
        let old=self.world;
        self.world=self.world.min(self.draft.worlds.len().saturating_sub(1));
        ui.horizontal_wrapped(|ui|{
            egui::ComboBox::from_id_salt("campaign_edit_world").selected_text(self.draft.worlds.get(self.world).map(|w|w.name.as_str()).unwrap_or("No worlds")).show_ui(ui,|ui|{
                for(i,w)in self.draft.worlds.iter().enumerate(){ui.selectable_value(&mut self.world,i,&w.name);}
            });
            if ui.button("Add world").clicked(){let id=unique("world",|id|self.draft.worlds.iter().any(|w|w.id==id));self.draft.worlds.push(World{id,name:"New world".into(),image:None,requires:vec![],levels:vec![],map:Some(WorldMap{size:[1200.,560.],decorations:vec![]})});self.world=self.draft.worlds.len()-1;}
            if ui.add_enabled(self.draft.worlds.len()>1,egui::Button::new("Remove world")).clicked(){self.draft.worlds.remove(self.world);self.world=self.world.min(self.draft.worlds.len()-1);self.selected=None;self.drag_item=None;self.view=Default::default();}
        });
        if old!=self.world {self.reset_selection();}
        if self.draft.worlds.is_empty(){return None;}
        let next_id=unique("level",|id|self.draft.level(id).is_some());
        let w=&mut self.draft.worlds[self.world];
        ui.label(format!("World ID: {}",w.id));text(ui,"World name",&mut w.name);prerequisites(ui,&mut w.requires);
        ui.horizontal(|ui|{ui.label("World illustration");optional_path(ui,"world_image",&mut w.image,&self.images);});
        ui.horizontal_wrapped(|ui|{
            if ui.add_enabled(!self.scenes.is_empty(),egui::Button::new("Add level")).clicked(){
                let scene=self.scenes[0].clone();let pos=w.map.as_ref().map(|map|[ (100.+w.levels.len() as f32*140.).clamp(40.,map.size[0]-40.),map.size[1]*0.5 ]);
                w.levels.push(Level{id:next_id,name:"New level".into(),scene,map_position:pos,requires:vec![]});self.selected=Some(Selection::Level(w.levels.len()-1));
            }
            if w.map.is_none() && ui.button("Create map").clicked(){
                let width=(w.levels.len() as f32*140.+160.).max(700.);w.map=Some(WorldMap{size:[width,560.],decorations:vec![]});
                for(i,l)in w.levels.iter_mut().enumerate(){l.map_position=Some([100.+i as f32*140.,280.]);}
            }
            if let Some(map)=&mut w.map {
                if ui.add_enabled(!self.images.is_empty(),egui::Button::new("Add decoration")).clicked(){
                    let image=w.image.clone().or_else(||self.images.first().cloned()).expect("enabled image button");
                    map.decorations.push(MapDecoration{image,center:[map.size[0]*0.5,map.size[1]*0.5],size:[160.,160.]});self.selected=Some(Selection::Decoration(map.decorations.len()-1));
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("level_or_decoration").selected_text(match self.selected{Some(Selection::Level(i))=>w.levels.get(i).map(|l|l.name.clone()).unwrap_or_default(),Some(Selection::Decoration(i))=>format!("Decoration {}",i+1),None=>"Select item".into()}).show_ui(ui,|ui|{
                for(i,l)in w.levels.iter().enumerate(){ui.selectable_value(&mut self.selected,Some(Selection::Level(i)),format!("{} · {}",i+1,l.name));}
                if let Some(map)=&w.map {for(i,d)in map.decorations.iter().enumerate(){ui.selectable_value(&mut self.selected,Some(Selection::Decoration(i)),format!("Decoration {} · {}",i+1,d.image.file_name().unwrap_or_default().to_string_lossy()));}}
            });
            if ui.add_enabled(self.selected.is_some(),egui::Button::new("Remove selected")).clicked(){match self.selected.take(){Some(Selection::Level(i)) if i<w.levels.len()=>{w.levels.remove(i);},Some(Selection::Decoration(i))=>{if let Some(map)=&mut w.map{if i<map.decorations.len(){map.decorations.remove(i);}}},_=>{}}self.drag_item=None;}
            if let Some(Selection::Level(i))=self.selected {
                if ui.add_enabled(i>0,egui::Button::new("Earlier")).clicked(){w.levels.swap(i,i-1);self.selected=Some(Selection::Level(i-1));}
                if ui.add_enabled(i+1<w.levels.len(),egui::Button::new("Later")).clicked(){w.levels.swap(i,i+1);self.selected=Some(Selection::Level(i+1));}
            }
        });
        if let Some(map)=&mut w.map {
            coords(ui,"Map width / height",&mut map.size,160.,100_000.);
            // Map dimensions cannot make existing markers invalid silently.
            for l in &mut w.levels {if let Some(p)=&mut l.map_position{for i in 0..2 {p[i]=p[i].clamp(40.,map.size[i]-40.);}}}
        }
        match self.selected {
            Some(Selection::Level(i))=>if let Some(l)=w.levels.get_mut(i){
                ui.label(format!("Level ID: {}",l.id));text(ui,"Level name",&mut l.name);prerequisites(ui,&mut l.requires);
                ui.horizontal(|ui|{ui.label("Scene");path_choice(ui,"level_scene",&mut l.scene,&self.scenes);});
                if let Some(map)=&w.map {let p=l.map_position.get_or_insert([map.size[0]*0.5,map.size[1]*0.5]);coords(ui,"Map X / Y",p,40.,100_000.);for j in 0..2{p[j]=p[j].clamp(40.,map.size[j]-40.);}}
            },
            Some(Selection::Decoration(i))=>if let Some(d)=w.map.as_mut().and_then(|m|m.decorations.get_mut(i)){
                ui.horizontal(|ui|{ui.label("Image");path_choice(ui,"decoration_image",&mut d.image,&self.images);});coords(ui,"Center X / Y",&mut d.center,-100_000.,100_000.);coords(ui,"Width / height",&mut d.size,1.,100_000.);
            }, None=>{}
        }
        if w.map.is_some(){
            ui.horizontal(|ui|{ui.label("Zoom");ui.add(egui::Slider::new(&mut self.zoom,0.1..=2.));ui.checkbox(&mut self.pan_mode,"Pan mode");if ui.button("Reset camera").clicked(){self.view=Default::default();}});
            ui.small("Drag a marker or decoration to move it. Pan mode drags the camera; wheel pans the map. Right-click an empty spot to place the selected item.");
            edit_canvas(ui,root,w,&mut self.view,self.zoom,self.pan_mode,&mut self.selected,&mut self.drag_item,&mut self.textures);
        }
        ui.separator();ui.small("Apply changes to the campaign TOML tab, then Save. The game and saved progress are not modified. Applying also checks that existing progress remains valid.");
        let apply=ui.button("Apply campaign draft").clicked();
        if apply||ui.button("Validate campaign").clicked(){match self.draft.to_toml(root).and_then(|t|{self.draft.load_progress(root)?;Ok(t)}){Ok(t)=>{self.error.clear();if apply{return Some(t);}ui.label("Campaign validation passed");},Err(e)=>self.error=e.to_string()}}
        if !self.error.is_empty(){ui.colored_label(Color32::LIGHT_RED,&self.error);}
        None
    }
}

/// Same content/view conversion as the game's map. Draw order and hit testing
/// share the same item list, so the uppermost decoration or level wins.
fn edit_canvas(ui:&mut Ui,root:&Path,w:&mut World,state:&mut ScrollCanvas,zoom:f32,pan:bool,selected:&mut Option<Selection>,drag:&mut Option<Selection>,textures:&mut BTreeMap<PathBuf,Result<LoadedTexture,String>>){
    let Some(map)=&mut w.map else{return;};
    let size=Vec2::new(ui.available_width().max(1.),340.);
    let (rect,response)=ui.allocate_exact_size(size,egui::Sense::click_and_drag());
    let view=CanvasView::new(map.size,[size.x,size.y],zoom);state.clamp(&view);
    if response.hovered(){let d=ui.input(|i|i.smooth_scroll_delta);state.scroll(&view,if view.max_offset()[1]==0.&&d.x.abs()<0.01{[-d.y,0.]}else{[-d.x,-d.y]});}
    if state.advance(&view,ui.input(|i|i.stable_dt)){ui.ctx().request_repaint();}
    let mut items=Vec::new();let mut kinds=Vec::new();
    for(i,d)in map.decorations.iter().enumerate(){items.push(CanvasItem{center:d.center,size:d.size});kinds.push(Selection::Decoration(i));}
    for(i,l)in w.levels.iter().enumerate(){if let Some(center)=l.map_position{items.push(CanvasItem{center,size:[80.,80.]});kinds.push(Selection::Level(i));}}
    let point_to_content=|p:Pos2|{let q=p-rect.min;view.to_content([q.x,q.y],state.offset)};
    if response.drag_started()&&!pan {
        let origin=ui.input(|i|i.pointer.press_origin()).or_else(||response.interact_pointer_pos());
        *drag=origin.and_then(|p|hit_test(&items,point_to_content(p))).map(|i|kinds[i]);if drag.is_some(){*selected=*drag;}
    }
    if response.clicked()&&!pan {if let Some(p)=response.interact_pointer_pos(){*selected=hit_test(&items,point_to_content(p)).map(|i|kinds[i]);}}
    let target=if !pan && response.secondary_clicked(){response.interact_pointer_pos().map(point_to_content).zip(*selected)}else if !pan && response.dragged(){response.interact_pointer_pos().map(point_to_content).zip(*drag)}else{None};
    if let Some((p,k))=target {match k{Selection::Level(i)=>{if let Some(l)=w.levels.get_mut(i){l.map_position=Some([p[0].clamp(40.,map.size[0]-40.),p[1].clamp(40.,map.size[1]-40.)]);}},Selection::Decoration(i)=>if let Some(d)=map.decorations.get_mut(i){d.center=[p[0].clamp(0.,map.size[0]),p[1].clamp(0.,map.size[1])];}}}
    if pan && response.dragged(){let d=ui.input(|i|i.pointer.delta());state.drag(&view,[d.x,d.y]);}
    if response.drag_stopped(){*drag=None;}
    let painter=ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let screen=|p:[f32;2]|{let q=view.to_view(p,state.offset);rect.min+Vec2::new(q[0],q[1])};
    painter.rect_filled(rect,0.,Color32::from_rgb(20,35,48));
    let canvas=Rect::from_min_max(screen([0.,0.]),screen(map.size));
    painter.rect_stroke(canvas,0.,Stroke::new(1.,Color32::LIGHT_BLUE),StrokeKind::Inside);
    let uv=Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.));
    for(i,d)in map.decorations.iter().enumerate(){
        let dst=Rect::from_center_size(screen(d.center),Vec2::new(d.size[0],d.size[1])*view.scale);
        if !dst.intersects(rect){continue;}
        if let Ok(t)=textures.entry(d.image.clone()).or_insert_with(||load_texture(ui.ctx(),root,&d.image,false)){painter.image(t.id(),dst,uv,Color32::WHITE);}
        if *selected==Some(Selection::Decoration(i)){painter.rect_stroke(dst,0.,Stroke::new(2.,Color32::YELLOW),StrokeKind::Inside);}
    }
    for pair in w.levels.windows(2){if let(Some(a),Some(b))=(pair[0].map_position,pair[1].map_position){painter.line_segment([screen(a),screen(b)],Stroke::new((7.*view.scale).max(2.),Color32::from_rgb(194,157,91)));}}
    for(i,l)in w.levels.iter().enumerate(){if let Some(pos)=l.map_position{let p=screen(pos);let radius=(28.*view.scale).max(9.);painter.circle_filled(p,radius,Color32::from_rgb(64,116,56));painter.circle_stroke(p,radius,Stroke::new(2.,if *selected==Some(Selection::Level(i)){Color32::YELLOW}else{Color32::WHITE}));painter.text(p,Align2::CENTER_CENTER,format!("{}",i+1),FontId::proportional((20.*view.scale).max(10.)),Color32::WHITE);painter.text(p+Vec2::new(0.,radius+2.),Align2::CENTER_TOP,&l.name,FontId::proportional(11.),Color32::WHITE);}}
    ui.small(format!("Canvas {:.0} × {:.0} · camera {:.0}, {:.0}",map.size[0],map.size[1],state.offset[0],state.offset[1]));
}

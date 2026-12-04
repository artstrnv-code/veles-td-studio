//! Visual initial-object authoring. A draft is edited, never a running game.
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, StrokeKind, Vec2};
use pvz2_engine::{
    animation::DrawSprite, animation_catalog::AnimationCatalog,
    creator::{self, EntityDocument, FieldBounds, scene_edit::SceneDraft},
    project::ProjectManifest, scenes::SceneObject, visual::AtlasResolver,
};
use std::{collections::BTreeMap, path::{Path, PathBuf}};
use super::asset_browser::{LoadedTexture, load_texture};

/// Frozen PAM poses use the same renderer as Preview. No game or Lua is run.
struct PoseArt {
    catalog: AnimationCatalog,
    atlas: AtlasResolver,
    parts: BTreeMap<String, Result<Vec<DrawSprite>, String>>,
    textures: BTreeMap<PathBuf, LoadedTexture>,
}
impl PoseArt {
    fn load(root: &Path, entities: &[EntityDocument]) -> Result<Option<Self>,String> {
        let manifest = ProjectManifest::from_toml(&creator::read_document(root,Path::new("project.toml")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
        let Some(p) = manifest.presentation else {return Ok(None);};
        let mut catalog = AnimationCatalog::load(root,&creator::read_document(root,&p.animation_catalog).map_err(|e|e.to_string())?)?;
        catalog.assign_profiles(entities.iter().filter_map(|e|e.animation_profile.as_deref().map(|p|(e.metadata.id.as_str(),p)))).map_err(|e|e.to_string())?;
        let atlas = AtlasResolver::from_toml(&creator::read_document(root,&p.atlas).map_err(|e|e.to_string())?)?;
        Ok(Some(Self {catalog,atlas,parts:BTreeMap::new(),textures:BTreeMap::new()}))
    }
    fn draw(&mut self, ui: &egui::Ui, root: &Path, painter: &egui::Painter, entity: &EntityDocument,
            object: &SceneObject, screen: impl Fn(f32,f32)->Pos2) -> Result<bool,String> {
        if !entity.visual_visible || !self.catalog.contains(&entity.metadata.id) {return Ok(false);}
        let id = &entity.metadata.id;
        if !self.parts.contains_key(id) {
            let pose = self.catalog.preview_player(id).and_then(|p|p.render_sprites());
            self.parts.insert(id.clone(),pose);
        }
        let parts = match self.parts.get(id).expect("cached pose") {
            Ok(parts)=>parts, Err(e)=>return Err(e.clone()),
        };
        for part in parts {
            if let Some(region)=self.atlas.resolve(&part.resource_id) {
                let path=Path::new("assets").join(&region.texture);
                if !self.textures.contains_key(&path) {self.textures.insert(path.clone(),load_texture(ui.ctx(),root,&path,false)?);}
            }
        }
        super::pam_view::draw(painter,parts,&self.atlas,&self.textures,[object.x,object.y],entity.visual_scale,entity.visual_origin,screen)
    }
}

#[derive(Default)]
pub struct LevelLayout {
    catalog: Option<Vec<EntityDocument>>,
    pose_art: Option<PoseArt>,
    textures: BTreeMap<PathBuf, Result<LoadedTexture,String>>,
    definition: String, filter: String, layer: String,
    snap: bool, selected: Option<usize>, moving: bool, error: String, art_error: String,
    show_poses: bool,
}
impl LevelLayout {
    pub fn ui(&mut self, ui: &mut egui::Ui, root: &Path, draft: &mut SceneDraft) {
        if self.catalog.is_none() {
            let result=creator::list_files(root,"entities",Some("toml")).and_then(|paths| paths.iter().map(|p| creator::read_document(root,p).and_then(|t| EntityDocument::parse(&t))).collect::<Result<Vec<_>,_>>());
            match result {
                Ok(mut catalog) => {
                    catalog.sort_by(|a,b| a.metadata.id.cmp(&b.metadata.id));
                    match PoseArt::load(root,&catalog) {
                        Ok(art)=>{self.show_poses=art.is_some();self.pose_art=art;},
                        Err(e)=>self.art_error=e,
                    }
                    self.catalog=Some(catalog);
                }
                Err(e) => { ui.label(e.to_string()); return; }
            }
        }
        let catalog=self.catalog.as_ref().expect("loaded catalog");
        let grid=draft.grid.as_ref().and_then(|g|g.build().ok());
        let lawn=grid.as_ref().map(|g|FieldBounds::from_grid(&g.layout));
        let background=draft.document.background_bounds.or(lawn).unwrap_or_default();
        let bounds=lawn.map_or(background,|g|g.union(background));
        if bounds.validate().is_err(){ui.label("Invalid field geometry");return;}
        ui.heading("Start layout");
        ui.small("Choose an entity, then click the field. Right-click a marker to select it. Move or remove the selected object. Occupied cells are real starting placements; free objects use world coordinates.");
        ui.horizontal(|ui|{ui.label("Filter entities");ui.text_edit_singleline(&mut self.filter);});
        let filter=self.filter.to_lowercase();
        egui::ComboBox::from_id_salt("layout_entity").selected_text(if self.definition.is_empty(){"Choose entity"}else{self.definition.as_str()}).show_ui(ui,|ui|{
            for e in catalog.iter().filter(|e|format!("{} {} {}",e.metadata.id,e.metadata.name,e.definition.faction).to_lowercase().contains(&filter)) {
                if ui.selectable_label(self.definition==e.metadata.id,format!("{} · {}",e.metadata.id,e.definition.faction)).clicked(){
                    self.definition=e.metadata.id.clone();
                    self.snap=e.inventory.is_some() && grid.is_some();
                    self.layer=draft.document.inventory.layer.clone(); self.moving=false;
                }
            }
        });
        if self.selected.is_some_and(|i|i>=draft.document.source.objects.len()){self.selected=None;self.moving=false;}
        ui.horizontal_wrapped(|ui|{
            ui.checkbox(&mut self.snap,"Occupy a cell");
            if let Some(g)=&grid {
                egui::ComboBox::from_id_salt("layout_layer").selected_text(&self.layer).show_ui(ui,|ui|{
                    for l in &g.layers {ui.selectable_value(&mut self.layer,l.clone(),l);}
                });
            }
            if ui.add_enabled(self.selected.is_some(),egui::Button::new("Move selected")).clicked(){self.moving=true;}
            if ui.add_enabled(self.selected.is_some(),egui::Button::new("Remove selected")).clicked(){
                if let Some(i)=self.selected.take(){draft.document.source.objects.remove(i);}self.moving=false;
            }
            if self.moving && ui.button("Cancel move").clicked(){self.moving=false;}
            if self.pose_art.is_some(){ui.checkbox(&mut self.show_poses,"Show PAM poses");}
        });
        let objects=&draft.document.source.objects;
        egui::ComboBox::from_id_salt("layout_existing").selected_text(self.selected.map(|i|format!("{}: {}",i+1,objects[i].definition)).unwrap_or_else(||"Select existing object".into())).show_ui(ui,|ui|{
            for(i,o)in objects.iter().enumerate(){ui.selectable_value(&mut self.selected,Some(i),format!("{}: {}",i+1,o.definition));}
        });
        // Numeric editing also supports objects outside the visible background.
        if let Some(i)=self.selected {
            let mut edited=draft.document.source.objects[i].clone();
            let mut changed=false;
            ui.horizontal(|ui|{
                ui.label("Selected X / Y");
                changed|=ui.add(egui::DragValue::new(&mut edited.x)).changed();
                changed|=ui.add(egui::DragValue::new(&mut edited.y)).changed();
                if let Some(g)=&grid {
                    let previous=edited.placement_layer.clone();
                    egui::ComboBox::from_id_salt("existing_placement_layer").selected_text(edited.placement_layer.as_deref().unwrap_or("Free object")).show_ui(ui,|ui|{
                        ui.selectable_value(&mut edited.placement_layer,None,"Free object");
                        for l in &g.layers{ui.selectable_value(&mut edited.placement_layer,Some(l.clone()),l);}
                    });
                    changed|=previous!=edited.placement_layer;
                }
            });
            if changed {match draft.put_initial_object(Some(i),edited){Ok(_)=>self.error.clear(),Err(e)=>self.error=e.to_string()}}
        }
        let scale=(ui.available_width().min(900.)/bounds.width).min(420./bounds.height).max(0.001);
        let (response,painter)=ui.allocate_painter(Vec2::new(bounds.width*scale,bounds.height*scale),egui::Sense::click());
        let rect=response.rect;
        let painter=painter.with_clip_rect(rect.intersect(ui.clip_rect()));
        let screen=|x:f32,y:f32|rect.min+Vec2::new((x-bounds.left)*scale,(y-bounds.top)*scale);
        let uv=Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.));
        painter.rect_filled(rect,0.,Color32::from_rgb(36,55,42));
        if let Some(path)=&draft.document.background {
            if let Ok(t)=self.textures.entry(path.clone()).or_insert_with(||load_texture(ui.ctx(),root,path,false)){
                painter.image(t.id(),Rect::from_min_max(screen(background.left,background.top),screen(background.right(),background.bottom())),uv,Color32::WHITE);
            }
        }
        if let Some(g)=&grid {
            let l=&g.layout;let stroke=Stroke::new(1.,Color32::from_white_alpha(128));
            for c in 0..=l.columns().min(4096){let x=l.left()+c as f32*l.cell_width();painter.line_segment([screen(x,l.top()),screen(x,l.bottom())],stroke);}
            for r in 0..=l.rows().min(4096){let y=l.top()+r as f32*l.cell_height();painter.line_segment([screen(l.left(),y),screen(l.right(),y)],stroke);}
        }
        // Draw back to front by Y; keep selection indices in the source array.
        let objects=&draft.document.source.objects;
        let mut order:Vec<_>=(0..objects.len()).collect();
        order.sort_by(|&a,&b|objects[a].y.total_cmp(&objects[b].y).then_with(||a.cmp(&b)));
        for &i in &order {
            let o=&objects[i];let p=screen(o.x,o.y);
            let col=if self.selected==Some(i){Color32::YELLOW}else if o.placement_layer.is_some(){Color32::LIGHT_GREEN}else{Color32::LIGHT_RED};
            let e=catalog.iter().find(|e|e.metadata.id==o.definition);
            let drawn=if self.show_poses {
                match (self.pose_art.as_mut(),e) {
                    (Some(art),Some(e))=>match art.draw(ui,root,&painter,e,o,screen){Ok(d)=>d,Err(e)=>{self.art_error=e;false}},
                    _=>false,
                }
            } else {false};
            if !drawn {
                let marker=Rect::from_center_size(p,Vec2::splat(26.));
                painter.rect_filled(marker,4.,Color32::from_black_alpha(180));
                let icon=e.and_then(|e|e.inventory.as_ref().and_then(|i|i.icon.as_ref()).or(e.texture.as_ref()));
                if let Some(path)=icon {
                    if let Ok(t)=self.textures.entry(path.clone()).or_insert_with(||load_texture(ui.ctx(),root,path,false)){
                        let sz=t.size_vec2();painter.image(t.id(),Rect::from_center_size(p,sz*(22./sz.x.max(sz.y).max(1.))),uv,Color32::WHITE);
                    }
                }
                painter.rect_stroke(marker,4.,Stroke::new(2.,col),StrokeKind::Inside);
            }else{painter.circle_stroke(p,5.,Stroke::new(2.,col));}
            if !drawn||self.selected==Some(i){painter.text(p+Vec2::new(0.,14.),egui::Align2::CENTER_TOP,&o.definition,egui::FontId::proportional(10.),Color32::WHITE);}
        }
        if let Some(p)=response.interact_pointer_pos(){
            if response.secondary_clicked(){
                self.selected=order.iter().rev().copied().find(|&i|{let o=&objects[i];screen(o.x,o.y).distance(p)<18.});self.moving=false;
            }
            if response.clicked(){
                let x=bounds.left+(p.x-rect.left())/scale;let y=bounds.top+(p.y-rect.top())/scale;
                let existing=self.selected.filter(|_|self.moving);
                let object=if let Some(i)=existing {
                    let mut o=objects[i].clone();o.x=x;o.y=y;Some(o)
                } else if !self.definition.is_empty() {
                    Some(SceneObject{definition:self.definition.clone(),x,y,placement_layer:self.snap.then(||self.layer.clone())})
                } else {None};
                if let Some(object)=object {
                    match draft.put_initial_object(existing,object){Ok(i)=>{self.selected=Some(i);self.moving=false;self.error.clear();},Err(e)=>self.error=e.to_string()}
                }
            }
        }
        if !self.error.is_empty(){ui.colored_label(Color32::LIGHT_RED,&self.error);}
        if !self.art_error.is_empty(){ui.small(format!("PAM fallback: {}",self.art_error));}
    }
}

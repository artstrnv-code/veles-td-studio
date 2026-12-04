//! Authoring-only PAM playback. Does not tick the game or dispatch frame events.
use super::asset_browser::LoadedTexture;
use eframe::egui::{self, Color32, Pos2, Stroke, Vec2};
use pvz2_engine::{animation::AnimationPlayer, animation_catalog::AnimationCatalog,
    creator::{self, EntityDocument}, project::ProjectManifest, visual::AtlasResolver};
use std::{collections::BTreeMap, path::{Path,PathBuf}, sync::Arc, time::{Duration,Instant}};
use super::{asset_browser, strings as s};

#[derive(Clone, PartialEq, Eq)]
enum Source { Entity(String), Raw(PathBuf) }
impl Source { fn label(&self)->String {match self{Self::Entity(id)=>format!("Entity: {id}"),Self::Raw(path)=>path.display().to_string()}} }

pub struct VisualEdit { pub path:PathBuf, pub scale:f32, pub origin:[f32;2] }
pub struct AnimationEditor {
    root:PathBuf, catalog:AnimationCatalog, atlas:AtlasResolver, sources:Vec<Source>,
    entities:BTreeMap<String,(PathBuf,EntityDocument)>, source:Option<Source>,
    player:Option<AnimationPlayer>, clip:Option<String>, textures:BTreeMap<PathBuf,LoadedTexture>,
    scale:f32, origin:[f32;2], zoom:f32, pan:Vec2, playing:bool, last:Instant, error:Option<String>,
}
impl AnimationEditor {
    pub fn new(ctx:&egui::Context,root:&Path,active:Option<&Path>,raw:Option<PathBuf>)->Result<Self,String>{
        let manifest=ProjectManifest::from_toml(&creator::read_document(root,Path::new("project.toml")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
        let presentation=manifest.presentation.ok_or("Project needs [presentation] with animation_catalog and atlas")?;
        let mut catalog=AnimationCatalog::load(root,&creator::read_document(root,&presentation.animation_catalog).map_err(|e|e.to_string())?)?;
        let atlas=AtlasResolver::from_toml(&creator::read_document(root,&presentation.atlas).map_err(|e|e.to_string())?)?;
        let mut entities=BTreeMap::new();
        for path in creator::list_files(root,"entities",Some("toml")).map_err(|e|e.to_string())?{
            if let Ok(doc)=creator::read_document(root,&path).and_then(|t|EntityDocument::parse(&t)){
                entities.insert(doc.metadata.id.clone(),(path,doc));
            }
        }
        catalog.assign_profiles(entities.iter().filter_map(|(id, (_, e))| e.animation_profile.as_deref().map(|p| (id.as_str(), p)))).map_err(|e|e.to_string())?;
        let mut ids:Vec<_>=catalog.definitions().map(str::to_owned).collect();ids.sort();
        let mut sources:Vec<_>=ids.into_iter().map(Source::Entity).collect();
        sources.extend(creator::list_files(root,"assets",None).map_err(|e|e.to_string())?.into_iter().filter(|p|asset_browser::is_pam(p)).map(Source::Raw));
        let preferred=raw.map(Source::Raw).or_else(||entities.iter().find(|(_, (p,_))|Some(p.as_path())==active).map(|(id,_)|Source::Entity(id.clone())));
        let initial=preferred.filter(|p|sources.contains(p)).or_else(||sources.first().cloned());
        let mut this=Self{root:root.to_owned(),catalog,atlas,sources,entities,source:None,player:None,clip:None,textures:BTreeMap::new(),scale:1.,origin:[0.,0.],zoom:1.,pan:Vec2::ZERO,playing:false,last:Instant::now(),error:None};
        if let Some(source)=initial{this.select(ctx,source);}else{this.error=Some("No animations found".into());}
        Ok(this)
    }
    fn select(&mut self,ctx:&egui::Context,source:Source){
        self.source=Some(source.clone());self.player=None;self.textures.clear();self.error=None;self.clip=None;self.playing=false;self.zoom=1.;self.pan=Vec2::ZERO;
        let result=(||->Result<AnimationPlayer,String>{
            let mut p=match &source {
                Source::Entity(id)=>self.catalog.preview_player(id)?,
                Source::Raw(path)=>{let file=creator::assets::asset_file(&self.root,path).map_err(|e|e.to_string())?;
                    if file.metadata().map_err(|e|e.to_string())?.len()>32*1024*1024{return Err("PAM JSON exceeds 32 MiB".into());}
                    let asset=pvz2_engine::pam_import::import_pam_json(&std::fs::read_to_string(file).map_err(|e|e.to_string())?)?;
                    let mut player=AnimationPlayer::new(Arc::new(asset));player.play_all(true);player}
            };
            // Load only textures referenced by this PAM, not the entire project.
            for image in &p.asset.images{
                let Some(region)=self.atlas.resolve(&image.resource_id) else {continue;};
                let path=Path::new("assets").join(&region.texture);
                if !self.textures.contains_key(&path){self.textures.insert(path.clone(),asset_browser::load_texture(ctx,&self.root,&path,false)?);}
            }
            p.set_paused(true);p.drain_events();Ok(p)
        })();
        match result{Ok(p)=>{
            self.scale=1.;self.origin=[0.,0.];
            if let Source::Entity(id)=&source{if let Some((_,e))=self.entities.get(id){self.scale=e.visual_scale;self.origin=e.visual_origin;}}
            if let Source::Entity(id)=&source {self.clip=self.catalog.initial_clip(id).map(str::to_owned);}
            self.player=Some(p);},Err(e)=>self.error=Some(e)}
        self.last=Instant::now();
    }
    fn choose_clip(&mut self,clip:Option<String>){
        if let Some(p)=&mut self.player{
            let result=if let Some(label)=&clip{p.play(label,p.looping)}else{p.play_all(p.looping);Ok(())};
            match result{Ok(())=>{self.clip=clip;p.set_paused(!self.playing);p.drain_events();self.last=Instant::now();},Err(e)=>self.error=Some(e)}
        }
    }
    /// Scrubbing deliberately skips event emission: the inspector is not a game host.
    fn seek(&mut self,frame:usize){
        if let Some(p)=&mut self.player{p.frame=frame.clamp(p.start_frame,p.end_frame);p.elapsed=0.;p.playing=true;p.set_paused(true);p.drain_events();self.playing=false;}
    }
    pub fn ui(&mut self,ui:&mut egui::Ui)->Option<VisualEdit>{
        let now=Instant::now();let dt=now.duration_since(self.last).as_secs_f64().min(0.1);self.last=now;
        if self.playing{if let Some(p)=&mut self.player{if let Err(e)=p.advance(dt){self.error=Some(e);self.playing=false;}p.drain_events();if !p.playing{self.playing=false;}}}
        let mut selected=self.source.clone();
        egui::ComboBox::from_id_salt("pam_source").selected_text(selected.as_ref().map(Source::label).unwrap_or_default()).show_ui(ui,|ui|{
            for src in &self.sources{ui.selectable_value(&mut selected,Some(src.clone()),src.label());}
        });
        if selected!=self.source{if let Some(src)=selected{self.select(ui.ctx(),src);}}
        let Some(p)=&self.player else{if let Some(e)=&self.error{ui.colored_label(Color32::LIGHT_RED,e);}return None;};
        let mut labels:Vec<_>=p.asset.main.labels.iter().map(|(name,frame)|(name.clone(),*frame)).collect();labels.sort_by(|a,b|a.1.cmp(&b.1).then_with(||a.0.cmp(&b.0)));
        let mut clip=self.clip.clone();
        egui::ComboBox::from_id_salt("pam_clip").selected_text(clip.as_deref().unwrap_or(s::ALL_FRAMES)).show_ui(ui,|ui|{
            ui.selectable_value(&mut clip,None,s::ALL_FRAMES);for (label,frame) in labels{ui.selectable_value(&mut clip,Some(label.clone()),format!("{label} ({frame})"));}
        });
        if clip!=self.clip{self.choose_clip(clip);}
        let p=self.player.as_mut().unwrap();let mut seek=None;let mut restart=false;
        ui.horizontal_wrapped(|ui|{
            if ui.button(if self.playing{s::PAUSE}else{s::PLAY}).clicked(){self.playing=!self.playing;if self.playing&&!p.playing{p.frame=p.start_frame;p.elapsed=0.;p.playing=true;}p.set_paused(!self.playing);}
            if ui.button(s::RESTART_CLIP).clicked(){restart=true;}
            if ui.button("< Frame").clicked(){seek=Some(p.frame.saturating_sub(1));}
            if ui.button("Frame >").clicked(){seek=Some(p.frame.saturating_add(1));}
            ui.checkbox(&mut p.looping,s::LOOP);
            ui.label(s::SPEED);ui.add(egui::DragValue::new(&mut p.speed).range(0.1..=4.).speed(0.05));
        });
        let mut frame=p.frame;
        if ui.add(egui::Slider::new(&mut frame,p.start_frame..=p.end_frame).text(s::FRAME)).changed(){seek=Some(frame);}
        ui.label(format!("{} / {} | {:.1} FPS",p.frame,p.end_frame,p.asset.main.fps));
        if restart{self.choose_clip(self.clip.clone());}if let Some(frame)=seek{self.seek(frame);}
        let mut edit=None;
        ui.horizontal_wrapped(|ui|{
            ui.label(s::SCALE);ui.add(egui::DragValue::new(&mut self.scale).range(0.01..=10.).speed(0.01));
            ui.label(s::ORIGIN);for v in &mut self.origin{ui.add(egui::DragValue::new(v).range(-10000.0..=10000.0).speed(1.));}
            ui.label(s::ZOOM);ui.add(egui::DragValue::new(&mut self.zoom).range(0.05..=10.).speed(0.05));
            if ui.button(s::RESET_VIEW).clicked(){self.zoom=1.;self.pan=Vec2::ZERO;}
        });
        if let Some(Source::Entity(id))=&self.source{if let Some((path,_))=self.entities.get(id){
            if ui.button(s::APPLY_VISUAL).clicked(){edit=Some(VisualEdit{path:path.clone(),scale:self.scale,origin:self.origin});}
            ui.small(s::APPLY_NOTE);
        }}
        let (response,painter)=ui.allocate_painter(Vec2::new(ui.available_width().max(200.),360.),egui::Sense::drag());
        if response.dragged(){self.pan+=ui.input(|i|i.pointer.delta());}
        let rect=response.rect;let center=rect.center()+self.pan;let painter=painter.with_clip_rect(rect);
        painter.rect_filled(rect,4.,Color32::from_rgb(30,36,42));
        painter.line_segment([Pos2::new(rect.left(),center.y),Pos2::new(rect.right(),center.y)],Stroke::new(1_f32,Color32::DARK_GRAY));
        painter.line_segment([Pos2::new(center.x,rect.top()),Pos2::new(center.x,rect.bottom())],Stroke::new(1_f32,Color32::DARK_GRAY));
        if let Some(p)=&self.player{match p.render_sprites().and_then(|parts|super::pam_view::draw(&painter,&parts,&self.atlas,&self.textures,[0.,0.],self.scale,self.origin,|x,y|center+Vec2::new(x,y)*self.zoom)){
            Ok(_)=>{},Err(e)=>{ui.colored_label(Color32::LIGHT_RED,e);}
        }}
        painter.circle_stroke(center,4.,Stroke::new(1_f32,Color32::LIGHT_BLUE));
        if let Some(e)=&self.error{ui.colored_label(Color32::LIGHT_RED,e);}
        if self.playing{ui.ctx().request_repaint_after(Duration::from_millis(16));}
        edit
    }
}

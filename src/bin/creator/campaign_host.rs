//! Standalone game host; uses the same real scene Preview as the editor.
use super::{asset_browser::{LoadedTexture, load_texture}, preview::Preview, scroll_list, scroll_canvas};
use eframe::{App, egui::{self, Color32, Vec2, Rect, Pos2, Align2, FontId, Stroke, StrokeKind}};
use pvz2_engine::{campaign::{Campaign, Progress, Screen, ScreenStack, Availability}, scenes::SceneStatus, ui_list::{Orientation, ScrollList}, ui_canvas::{CanvasItem, ScrollCanvas}};
use std::{path::PathBuf, collections::BTreeMap};

pub struct CampaignHost {
    root: PathBuf, save_root: PathBuf, data: Option<Campaign>, progress: Progress, screen: ScreenStack,
    worlds: ScrollList, levels: BTreeMap<String, ScrollList>, maps: BTreeMap<String, ScrollCanvas>, textures: BTreeMap<PathBuf, LoadedTexture>,
    preview: Option<Preview>, error: Option<String>, smooth: bool, debug: bool,
}
impl CampaignHost {
    pub fn new(cc: &eframe::CreationContext<'_>, root: PathBuf) -> Self {
        Self::with_save_root(cc, root.clone(), root)
    }
    pub fn with_save_root(cc: &eframe::CreationContext<'_>, root: PathBuf, save_root: PathBuf) -> Self {
        let mut host = Self { root, save_root, data: None, progress: Progress::default(), screen: ScreenStack::default(), worlds: ScrollList::default(), levels: BTreeMap::new(), maps: BTreeMap::new(), textures: BTreeMap::new(), preview: None, error: None, smooth:true, debug:false };
        host.load(&cc.egui_ctx); host
    }
    fn load(&mut self, ctx: &egui::Context) {
        match Campaign::load(&self.root).and_then(|c| c.load_progress(&self.save_root).map(|p|(c,p))) {
            Ok((data,progress)) => {
                self.error=None; self.progress=progress; self.textures.clear();
                for path in data.asset_paths() {
                    if self.textures.contains_key(path) { continue; }
                    match load_texture(ctx,&self.root,path,false) { Ok(t)=>{self.textures.insert(path.clone(),t);},Err(e)=>self.error=Some(format!("{}: {e}",path.display())) }
                }
                self.data=Some(data);
            }, Err(e)=>{self.data=None;self.error=Some(e.to_string());}
        }
    }
    fn start(&mut self, ctx:&egui::Context, id:&str) {
        let Some(data)=&self.data else{return;};
        if data.availability(id,&self.progress)==Availability::Locked{return;}
        let Some((world,level))=data.level(id) else{return;};
        let mut preview=Preview::from_context(ctx,self.root.clone(),level.scene.clone());
        preview.campaign_mode(self.smooth,self.debug);
        self.preview=Some(preview);self.screen.current=Screen::Playing{world:world.id.clone(),level:id.to_owned()};
    }
    fn record_victory(&mut self, id:&str) {
        let Some(data)=&self.data else{return;};
        if self.progress.completed.contains(id){return;}
        let mut next=self.progress.clone();
        match data.finish(&mut next,id,SceneStatus::Victory).and_then(|_|data.save_progress(&self.save_root,&next)) {
            Ok(())=>{self.progress=next;self.error=None;},Err(e)=>self.error=Some(format!("Progress not saved: {e}")),
        }
    }
}
fn picture(p:&egui::Painter, r:Rect, t: &LoadedTexture, cover:bool) {
    let s=t.size_vec2();let scale=if cover {(r.width()/s.x).max(r.height()/s.y)}else{(r.width()/s.x).min(r.height()/s.y)};
    let dst=Rect::from_center_size(r.center(),s*scale);
    p.with_clip_rect(r.intersect(p.clip_rect())).image(t.id(),dst,Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.)),Color32::WHITE);
}
/// Original button art is stretched only through the center, retaining its edges.
fn button_face(p:&egui::Painter,r:Rect,art:Option<&LoadedTexture>,hovered:bool) {
    if let Some(t)=art {
        let edge=(r.height()*0.38).min(r.width()*0.30);
        let uv_edge=0.22;
        for (x0,x1,u0,u1) in [(r.left(),r.left()+edge,0.,uv_edge),(r.left()+edge,r.right()-edge,uv_edge,1.-uv_edge),(r.right()-edge,r.right(),1.-uv_edge,1.)] {
            p.image(t.id(),Rect::from_min_max(Pos2::new(x0,r.top()),Pos2::new(x1,r.bottom())),Rect::from_min_max(Pos2::new(u0,0.),Pos2::new(u1,1.)),Color32::WHITE);
        }
    } else {
        p.rect_filled(r,11.,if hovered {Color32::from_rgb(90,150,42)} else {Color32::from_rgb(55,102,30)});
        p.rect_stroke(r,11.,Stroke::new(2_f32,Color32::from_rgb(190,218,127)),StrokeKind::Inside);
    }
}
fn shadow_text(p:&egui::Painter,pos:Pos2,align:Align2,text:&str,size:f32,color:Color32) {
    p.text(pos+Vec2::new(1.5,2.),align,text,FontId::proportional(size),Color32::from_black_alpha(220));
    p.text(pos,align,text,FontId::proportional(size),color);
}
fn button(ui:&mut egui::Ui,text:&str,art:Option<&LoadedTexture>,pressed:Option<&LoadedTexture>,size:Vec2)->bool {
    let (r,response)=ui.allocate_exact_size(size,egui::Sense::click());
    let active=response.hovered() || response.is_pointer_button_down_on();
    button_face(ui.painter(),r,if active {pressed.or(art)}else{art},active);
    shadow_text(ui.painter(),r.center()-Vec2::new(0.,1.),Align2::CENTER_CENTER,text,(size.y*0.38).clamp(14.,26.),Color32::WHITE);
    response.clicked()
}
/// A consistent centered header with a large hit target, not an editor toolbar.
fn header(ui:&mut egui::Ui,title:&str,summary:&str,back:Option<&LoadedTexture>,back_pressed:Option<&LoadedTexture>)->bool {
    let (r,_)=ui.allocate_exact_size(Vec2::new(ui.available_width().max(1.),60.),egui::Sense::hover());
    let back_rect=Rect::from_min_size(r.min+Vec2::new(2.,3.),Vec2::new(54.,52.));
    let resp=ui.interact(back_rect,ui.id().with("campaign_back"),egui::Sense::click());
    let p=ui.painter();let art=if resp.hovered() || resp.is_pointer_button_down_on(){back_pressed.or(back)}else{back};
    if let Some(t)=art {picture(p,back_rect,t,false);}else{button_face(p,back_rect,None,resp.hovered());shadow_text(p,back_rect.center(),Align2::CENTER_CENTER,"<",26.,Color32::WHITE);}
    let title_rect=Rect::from_min_max(Pos2::new(r.left()+64.,r.top()),Pos2::new((r.right()-64.).max(r.left()+65.),r.bottom()));
    let title_p=p.with_clip_rect(title_rect.intersect(p.clip_rect()));
    let title_pos=Pos2::new(r.center().x,r.top()+18.);
    shadow_text(&title_p,title_pos,Align2::CENTER_CENTER,title,if r.width()<460.{23.}else{32.},Color32::from_rgb(255,241,190));
    shadow_text(&title_p,Pos2::new(r.center().x,r.bottom()-10.),Align2::CENTER_BOTTOM,summary,15.,Color32::from_rgb(209,225,238));
    resp.on_hover_text("Back").clicked()
}
fn progress_bar(p:&egui::Painter,r:Rect,done:usize,total:usize) {
    p.rect_filled(r,4.,Color32::from_black_alpha(170));
    let fraction=if total>0 {(done as f32/total as f32).clamp(0.,1.)}else{0.};
    if fraction>0. {p.rect_filled(Rect::from_min_size(r.min,Vec2::new(r.width()*fraction,r.height())),4.,Color32::from_rgb(152,204,67));}
}
fn stage_plate(p:&egui::Painter,r:Rect,selected:bool,hovered:bool,locked:bool) {
    p.rect_filled(r.translate(Vec2::new(0.,4.)),14.,Color32::from_black_alpha(110));
    let fill=if locked {Color32::from_rgb(43,49,55)} else if hovered {Color32::from_rgb(61,86,49)} else {Color32::from_rgb(34,61,48)};
    p.rect_filled(r,14.,fill);
    let border=if locked{Color32::from_gray(95)}else if hovered || selected{Color32::from_rgb(244,210,112)}else{Color32::from_rgb(118,158,100)};
    p.rect_stroke(r,14.,Stroke::new(if hovered||selected{2.5_f32}else{1.5_f32},border),StrokeKind::Inside);
}
impl App for CampaignHost {
    fn update(&mut self,ctx:&egui::Context,frame:&mut eframe::Frame){
        if let Screen::Playing{level,..}=self.screen.current.clone(){
            // Observe victory before AND after update (the update can restart a scene).
            if self.preview.as_ref().and_then(Preview::status)==Some(SceneStatus::Victory){self.record_victory(&level);}
            let cancel_tool=self.preview.as_ref().is_some_and(Preview::pointer_action_active);
            let (status,back)=if let Some(p)=&mut self.preview {p.update(ctx,frame);(p.status(),p.return_requested())}else{(None,true)};
            if status==Some(SceneStatus::Victory){self.record_victory(&level);}
            if back || (!cancel_tool && ctx.input(|i| i.key_pressed(egui::Key::Escape))){self.preview=None;self.screen.back();}
            return;
        }
        if ctx.input(|i|i.key_pressed(egui::Key::Escape)){self.screen.back();}
        let mut start=None;
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::from_rgb(20,31,43)).inner_margin(egui::Margin::same(18))).show(ctx,|ui|{
            let Some(data)=&self.data else{ui.heading("Campaign unavailable");if let Some(e)=&self.error{ui.label(e);}if ui.button("Retry").clicked(){self.load(ctx);}return;};
            if let Some(t)=data.background.as_ref().and_then(|p|self.textures.get(p)){
                picture(ui.painter(),ui.max_rect(),t,true);
                ui.painter().rect_filled(ui.max_rect(),0.,Color32::from_black_alpha(if self.screen.current==Screen::Main{18}else{48}));
            }
            if let Some(e)=&self.error{ui.colored_label(Color32::LIGHT_RED,e);}
            let art=data.button_art.as_ref().and_then(|p|self.textures.get(p));
            let pressed=data.button_pressed_art.as_ref().and_then(|p|self.textures.get(p));
            let back=data.back_art.as_ref().and_then(|p|self.textures.get(p));
            let back_pressed=data.back_pressed_art.as_ref().and_then(|p|self.textures.get(p));
            match self.screen.current.clone(){
                Screen::Main=>{
                    let h=ui.available_height();let w=ui.available_width();
                    ui.vertical_centered(|ui|{
                        let logo_h=(h*0.23).clamp(65.,150.);let bh=(h*0.12).clamp(40.,66.);
                        ui.add_space(((h-logo_h-3.*bh-58.)*0.30).max(0.));
                        if let Some(t)=data.logo.as_ref().and_then(|p|self.textures.get(p)){
                            let (r,_)=ui.allocate_exact_size(Vec2::new(w.min(650.),logo_h),egui::Sense::hover());picture(ui.painter(),r,t,false);
                        }else{ui.heading(&data.title);}
                        ui.add_space(22.);
                        let size=Vec2::new(w.min(275.),bh);
                        if button(ui,"Play",art,pressed,size){self.screen.current=Screen::Worlds;}ui.add_space(7.);
                        if button(ui,"Settings",art,pressed,size){self.screen.current=Screen::Settings;}ui.add_space(7.);
                        if button(ui,"Exit",art,pressed,size){ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
                    });
                },
                Screen::Settings=>{
                    if header(ui,"Settings","Display",back,back_pressed){self.screen.back();return;}
                    ui.add_space(16.);ui.vertical_centered(|ui|{
                        ui.checkbox(&mut self.smooth,"Smooth animations");ui.checkbox(&mut self.debug,"Debug labels");
                        ui.label("Applies to levels opened in this session.");
                    });
                },
                Screen::Worlds=>{
                    let total=data.worlds.iter().map(|w|w.levels.len()).sum::<usize>();
                    let summary=format!("{} / {} levels completed",self.progress.completed.len(),total);
                    if header(ui,"Choose your world",&summary,back,back_pressed){self.screen.back();return;}
                    let h=ui.available_height();let w=ui.available_width();
                    let item_h=(h-44.).clamp(180.,410.);let item_w=(w*0.31).clamp(180.,310.).min(w.max(1.));
                    ui.add_space(((h-item_h-44.)*0.45).max(0.));
                    let chosen=scroll_list::show(ui,&mut self.worlds,Orientation::Horizontal,data.worlds.len(),Vec2::new(item_w,item_h),12.,|i|data.world_open(&data.worlds[i],&self.progress),|p,r,i,selected,hovered|{
                        let w=&data.worlds[i];let open=data.world_open(w,&self.progress);
                        let done=w.levels.iter().filter(|l|self.progress.completed.contains(&l.id)).count();
                        // Let the original island silhouette float against the space background.
                        let tile=r.shrink(3.);
                        if hovered || selected {p.rect_filled(tile,19.,Color32::from_rgba_unmultiplied(16,37,53,105));}
                        if let Some(t)=w.image.as_ref().and_then(|a|self.textures.get(a)){
                            let art_box=Rect::from_min_max(tile.min+Vec2::new(6.,5.),Pos2::new(tile.right()-6.,tile.bottom()-76.));
                            picture(p,art_box,t,false);
                        }
                        let plate=Rect::from_min_max(Pos2::new(tile.left()+5.,tile.bottom()-77.),Pos2::new(tile.right()-5.,tile.bottom()));
                        stage_plate(p,plate,selected,hovered,!open);
                        let text_color=if open{Color32::from_rgb(255,241,190)}else{Color32::GRAY};
                        let title=p.layout(w.name.clone(),FontId::proportional(if tile.width()<215.{17.}else{21.}),text_color,plate.width()-14.);
                        p.galley(Pos2::new(plate.center().x-title.size().x*0.5,plate.top()+7.),title,text_color);
                        shadow_text(p,Pos2::new(plate.center().x,plate.bottom()-20.),Align2::CENTER_CENTER,&if open{format!("{done} / {}",w.levels.len())}else{"Locked".into()},14.,Color32::WHITE);
                        progress_bar(p,Rect::from_min_size(Pos2::new(plate.left()+16.,plate.bottom()-8.),Vec2::new((plate.width()-32.).max(1.),4.)),done,w.levels.len());
                    });
                    if let Some(i)=chosen{self.screen.current=Screen::Levels(data.worlds[i].id.clone());}
                },
                Screen::Levels(id)=>{if let Some(w)=data.world(&id){
                    let done=w.levels.iter().filter(|l|self.progress.completed.contains(&l.id)).count();
                    if header(ui,&w.name,&format!("{done} / {} completed",w.levels.len()),back,back_pressed){self.screen.back();return;}
                    if let Some(map)=&w.map {
                        let items:Vec<_>=w.levels.iter().map(|l|CanvasItem{center:l.map_position.expect("validated map position"),size:[112.,104.]}).collect();
                        let canvas=self.maps.entry(id.clone()).or_default();
                        let chosen=scroll_canvas::show(ui,canvas,map.size,None,&items,|i|data.availability(&w.levels[i].id,&self.progress)!=Availability::Locked,|f,selected,hovered|{
                            let p=f.painter;let scale=f.view.scale;
                            // Decorations and nodes use the same coordinate transform and clip.
                            for d in &map.decorations {
                                let rect=f.item_rect(CanvasItem{center:d.center,size:d.size});
                                if rect.intersects(f.rect) {if let Some(t)=self.textures.get(&d.image){picture(p,rect,t,false);}}
                            }
                            // The route joins the authored nodes in campaign order.
                            // Smooth curve segments are sampled in content space.
                            let mut route=Vec::new();
                            for pair in items.windows(2) {
                                let a=pair[0].center;let b=pair[1].center;
                                for j in (if route.is_empty() { 0 } else { 1 })..=16 {
                                    let t=j as f32/16.;let q=t*t*(3.-2.*t);
                                    route.push(f.point([a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*q]));
                                }
                            }
                            if route.len()>1 {
                                p.add(egui::Shape::line(route.clone(),Stroke::new(24.*scale,Color32::from_rgb(46,48,62))));
                                p.add(egui::Shape::line(route.clone(),Stroke::new(16.*scale,Color32::from_rgb(161,123,77))));
                                p.add(egui::Shape::line(route,Stroke::new(4.*scale,Color32::from_rgb(222,190,122))));
                            }
                            for (i,item) in items.iter().copied().enumerate(){
                                let r=f.item_rect(item);if !r.intersects(f.rect){continue;}
                                let l=&w.levels[i];let status=data.availability(&l.id,&self.progress);let locked=status==Availability::Locked;
                                let center=r.center();let radius=36.*scale;
                                if hovered==Some(i)||selected==Some(i){p.circle_stroke(center,radius+7.*scale,Stroke::new(3.*scale,Color32::from_rgb(255,223,124)));}
                                p.circle_filled(center+Vec2::new(0.,6.*scale),radius,Color32::from_black_alpha(160));
                                let fill=match status{Availability::Completed=>Color32::from_rgb(86,154,42),Availability::Available=>Color32::from_rgb(193,139,60),Availability::Locked=>Color32::from_gray(76)};
                                p.circle_filled(center,radius,fill);
                                p.circle_stroke(center,radius,Stroke::new(3.*scale,Color32::from_rgb(235,207,141)));
                                p.circle_stroke(center,radius-6.*scale,Stroke::new(1.4*scale,Color32::from_black_alpha(120)));
                                shadow_text(p,center,Align2::CENTER_CENTER,&format!("{}",i+1),30.*scale,Color32::WHITE);
                                let label=match status{Availability::Completed=>"Cleared",Availability::Available=>"Play",Availability::Locked=>"Locked"};
                                let plate=Rect::from_center_size(center+Vec2::new(0.,47.*scale),Vec2::new(84.,23.)*scale);
                                p.rect_filled(plate,7.*scale,Color32::from_black_alpha(195));
                                shadow_text(p,plate.center(),Align2::CENTER_CENTER,label,13.*scale,if locked{Color32::GRAY}else{Color32::WHITE});
                            }
                            // A fixed caption is deliberately not affected by camera movement.
                            if let Some(i)=hovered.or(selected).filter(|i|*i<w.levels.len()) {
                                let l=&w.levels[i];let caption=Rect::from_center_size(Pos2::new(f.rect.center().x,f.rect.bottom()-21.),Vec2::new(f.rect.width().min(420.),34.));
                                p.rect_filled(caption,10.,Color32::from_black_alpha(190));
                                let cp=p.with_clip_rect(caption.intersect(f.rect));
                                shadow_text(&cp,caption.center(),Align2::CENTER_CENTER,&l.name,17.,Color32::from_rgb(255,241,190));
                            }
                        });
                        if let Some(i)=chosen{start=Some(w.levels[i].id.clone());}
                        return;
                    }
                    let h=ui.available_height();let width=ui.available_width();
                    // Use the same generic list as world selection, not a second navigation system.
                    let item_h=(h*0.51).clamp(170.,230.);let item_w=(width*0.19).clamp(148.,190.).min(width.max(1.));
                    let art_h=(h-item_h-57.).clamp(0.,135.);
                    if art_h>=32. {if let Some(t)=w.image.as_ref().and_then(|p|self.textures.get(p)){
                        let (r,_)=ui.allocate_exact_size(Vec2::new(width,art_h),egui::Sense::hover());picture(ui.painter(),r,t,false);
                    }}
                    ui.add_space(((h-art_h-item_h-53.)*0.33).max(0.));
                    let list=self.levels.entry(id).or_default();
                    let chosen=scroll_list::show(ui,list,Orientation::Horizontal,w.levels.len(),Vec2::new(item_w,item_h),12.,|i|data.availability(&w.levels[i].id,&self.progress)!=Availability::Locked,|p,r,i,selected,hovered|{
                        let l=&w.levels[i];let a=data.availability(&l.id,&self.progress);let locked=a==Availability::Locked;
                        let tile=r.shrink(4.);stage_plate(p,tile,selected,hovered,locked);
                        let medal=Pos2::new(tile.center().x,tile.top()+39.);
                        p.circle_filled(medal,29.,if a==Availability::Completed{Color32::from_rgb(141,181,62)}else if locked{Color32::from_gray(85)}else{Color32::from_rgb(176,127,50)});
                        p.circle_stroke(medal,29.,Stroke::new(2_f32,Color32::from_rgb(239,210,139)));
                        shadow_text(p,medal,Align2::CENTER_CENTER,&format!("{}",i+1),32.,Color32::WHITE);
                        let color=if locked{Color32::GRAY}else{Color32::from_rgb(255,241,190)};
                        let galley=p.layout(l.name.clone(),FontId::proportional(16.),color,(tile.width()-16.).max(1.));
                        let title_region=Rect::from_min_max(Pos2::new(tile.left()+6.,tile.top()+74.),Pos2::new(tile.right()-6.,tile.bottom()-42.));
                        p.with_clip_rect(title_region.intersect(p.clip_rect())).galley(Pos2::new(tile.center().x-galley.size().x*0.5,title_region.top()),galley,color);
                        let button_rect=Rect::from_min_max(Pos2::new(tile.left()+12.,tile.bottom()-39.),Pos2::new(tile.right()-12.,tile.bottom()-8.));
                        if !locked{button_face(p,button_rect,if hovered{pressed.or(art)}else{art},hovered);}else{p.rect_filled(button_rect,8.,Color32::from_black_alpha(90));}
                        let label=match a{Availability::Locked=>"Locked",Availability::Available=>"Play",Availability::Completed=>"Replay"};
                        shadow_text(p,button_rect.center(),Align2::CENTER_CENTER,label,15.,if locked{Color32::GRAY}else{Color32::WHITE});
                    });
                    if let Some(i)=chosen{start=Some(w.levels[i].id.clone());}
                }},Screen::Playing{..}=>{}
            }
        });
        if let Some(id)=start{self.start(ctx,&id);}
    }
}

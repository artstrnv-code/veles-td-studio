//! Simple graphical host for authored scenes. It draws the real Core snapshots,
//! never a parallel simulation. PAM and static textures are optional; placeholders
//! remain useful for authoring before art exists.
use super::asset_browser::LoadedTexture;
use eframe::egui::{self, Color32, Pos2, Rect, Vec2, Stroke, StrokeKind};
use pvz2_engine::{Game, WorldPosition, animation::DrawSprite, creator::{Inventory, InventoryDock, InventoryView, MenuView}, project::ProjectRuntime, scenes::{SceneCommand, SceneStatus}};
use std::{collections::BTreeMap, path::{Path, PathBuf}, time::{Duration, Instant}};
use super::strings as s;
/// Render-only snapshots, never written back into the simulation or picking logic.
struct RenderPose {
    position: WorldPosition,
    state: Option<String>,
    frame: Option<usize>,
    lifecycle: pvz2_engine::LifecycleState,
    parts: Vec<DrawSprite>,
}
#[derive(Default)]
struct RenderHistory {
    previous: BTreeMap<u64, RenderPose>,
    current: BTreeMap<u64, RenderPose>,
    tick: Option<u64>,
}
impl RenderHistory {
    fn capture(game: &Game) -> BTreeMap<u64, RenderPose> {
        game.object_snapshots().into_iter().filter_map(|object| {
            let position = object.position?;
            Some((object.id.0, RenderPose {
                position,
                state: game.logical_animation_state(object.id).map(str::to_owned),
                frame: game.animation_state(object.id).map(|v| v.0),
                lifecycle: object.lifecycle,
                parts: game.draw_sprites(object.id).unwrap_or(&[]).to_vec(),
            }))
        }).collect()
    }
    fn sync(&mut self, game: &Game) {
        let tick = game.tick_index();
        if self.tick == Some(tick) { return; }
        let current = Self::capture(game);
        // Never interpolate across skipped ticks, reloads or a large catch-up jump.
        self.previous = if self.tick.and_then(|v| v.checked_add(1)) == Some(tick) {
            std::mem::take(&mut self.current)
        } else { BTreeMap::new() };
        self.current = current;
        self.tick = Some(tick);
    }
    fn reset(&mut self) { *self = Self::default(); }
}
struct Session { runtime: ProjectRuntime, inventory: Inventory, card: Option<String>, shovel: bool, interaction_tool: bool, history: RenderHistory }
pub struct Preview { campaign_mode: bool, return_requested: bool, root: PathBuf, path: PathBuf, session: Option<Session>, error: Option<String>, last: Instant, textures: BTreeMap<PathBuf, LoadedTexture>, running: bool, debug_labels: bool, smooth_visuals: bool, notice: Option<(String, Instant)> }
impl Preview {
    pub fn new(cc: &eframe::CreationContext<'_>, root: PathBuf, path: PathBuf) -> Self {
        Self::from_context(&cc.egui_ctx, root, path)
    }
    pub fn from_context(ctx: &egui::Context, root: PathBuf, path: PathBuf) -> Self {
        let mut p=Self { campaign_mode:false,return_requested:false,root,path,session:None,error:None,last:Instant::now(),textures:BTreeMap::new(),running:true,debug_labels:false,smooth_visuals:true,notice:None };p.reload(ctx);p
    }
    pub fn campaign_mode(&mut self, smooth: bool, debug: bool) { self.campaign_mode = true; self.smooth_visuals = smooth; self.debug_labels = debug; }
    pub fn return_requested(&self) -> bool { self.return_requested }
    /// Escape first cancels a held card/tool/armed launcher, then exits a campaign level.
    pub fn pointer_action_active(&self) -> bool {
        self.session.as_ref().is_some_and(|s|s.card.is_some() || s.shovel || s.interaction_tool || s.runtime.game.script_value(None,"pointer_aim").is_some())
    }
    pub fn status(&self) -> Option<SceneStatus> { self.session.as_ref().map(|s| s.runtime.game.scene().status()) }
    fn load(root:&Path,path:&Path)->Result<Session,pvz2_engine::GameError>{
        let is_scene=path.starts_with("scenes");
        let mut runtime=ProjectRuntime::load_with_scene(root,is_scene.then_some(path),false)?;
        if path.starts_with("entities") {
            runtime.preview_entity(path)?;
        }else if path.starts_with("components") {runtime.preview_component(path)?;}
        else if !is_scene {return Err(pvz2_engine::GameError::InvalidContent("unsupported preview document".into()));}
        let inventory=runtime.inventory()?;
        Ok(Session{runtime,inventory,card:None,shovel:false,interaction_tool:false,history:RenderHistory::default()})
    }
    fn reload(&mut self,ctx:&egui::Context){
        self.notice = None;
        match Self::load(&self.root,&self.path){
            Ok(session)=>{self.textures.clear();self.error=None;let mut paths=Vec::new();
                for entity in session.runtime.entities.values(){paths.extend(entity.texture.iter().cloned());if let Some(item)=&entity.inventory{paths.extend(item.icon.iter().cloned());}}
                if let Some(scene)=&session.runtime.scene_document{paths.extend(scene.background.iter().cloned());paths.extend(scene.projectile_visual.texture.iter().cloned());paths.extend(scene.inventory.view.asset_paths().cloned());paths.extend(scene.menu.asset_paths().cloned());}
                if let Some(atlas)=&session.runtime.atlas { paths.extend(atlas.regions().map(|r| Path::new("assets").join(&r.texture))); }
                for p in paths{if self.textures.contains_key(&p){continue;}
                    let result=super::asset_browser::load_texture(ctx,&self.root,&p,false);
                    match result{Ok(t)=>{self.textures.insert(p,t);},Err(e)=>self.error=Some(format!("Texture {}: {e}",p.display()))}
                }
                self.session=Some(session);self.running=true;self.last=Instant::now();},
            Err(e)=>{self.session=None;self.error=Some(e.to_string());self.running=false;}
        }
    }
    fn set_paused(&mut self, paused: bool) {
        if let Some(session) = &mut self.session {
            match session.runtime.game.apply_scene_command(SceneCommand::Pause(paused)) {
                Ok(_) => { self.running = !paused; session.history.reset(); self.last = Instant::now(); },
                Err(e) => self.error = Some(e.to_string()),
            }
        }
    }
    fn card_label(ui: &mut egui::Ui, id: &str, session: &Session, textures: &BTreeMap<PathBuf, LoadedTexture>, selected: bool, remaining: f64) -> bool {
        let Some(item) = session.inventory.item(id) else { return false; };
        let name = session.runtime.entities.get(id).map(|e| e.metadata.name.as_str()).filter(|n| !n.is_empty()).unwrap_or(id);
        let icon = item.icon.as_ref().and_then(|p| textures.get(p));
        let cost = format!("{} {}", item.cost, item.resource);
        let fraction = if item.cooldown > 0. { (remaining / item.cooldown).clamp(0., 1.) as f32 } else { 0. };
        let affordable = session.runtime.game.scene().resources().can_spend(&item.resource, item.cost).unwrap_or(false);
        let v = &session.inventory.config.view;
        Self::draw_card(ui, v, textures, icon, name, Some(&cost), selected, remaining, fraction, !affordable && session.inventory.started())
    }
    /// Same card renderer for Choose and the running inventory. All sizes are UI
    /// points; they are independent from world coordinates and zoom.
    fn draw_card(ui: &mut egui::Ui, v: &InventoryView, textures: &BTreeMap<PathBuf, LoadedTexture>, icon: Option<&LoadedTexture>, name: &str, cost: Option<&str>, selected: bool, remaining: f64, fraction: f32, unaffordable: bool) -> bool {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(v.card_width, v.card_height), egui::Sense::click());
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        let rgb = |c: [u8;3]| Color32::from_rgb(c[0], c[1], c[2]);
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.,1.));
        painter.rect_filled(rect, 5., rgb(v.card_color));
        if let Some(t) = v.card_background.as_ref().and_then(|p| textures.get(p)) { painter.image(t.id(), rect, uv, Color32::WHITE); }
        let text = rgb(v.text_color);
        let name_visible = v.show_name || cost.is_none() || icon.is_none() || v.icon_size == 0.;
        let lines = name_visible as u8 + (v.show_cost && cost.is_some()) as u8;
        let reserved = f32::from(lines) * 15. + if v.show_cooldown && cost.is_some() { 17. } else { 0. };
        let art_height = (rect.height() - reserved - 8.).max(0.);
        if let Some(t) = icon {
            let limit = v.icon_size.min(art_height).min(rect.width() - 8.);
            if limit > 0. {
                let size = t.size_vec2(); let fit = size * (limit / size.x.max(size.y).max(1.));
                painter.image(t.id(), Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 4. + art_height * 0.5), fit), uv, Color32::WHITE);
            }
        }
        let mut y = rect.top() + 4. + art_height;
        if name_visible { painter.text(Pos2::new(rect.center().x,y),egui::Align2::CENTER_TOP,name,egui::FontId::proportional(12.),text); y += 15.; }
        if let Some(cost) = cost.filter(|_| v.show_cost) { painter.text(Pos2::new(rect.center().x,y),egui::Align2::CENTER_TOP,cost,egui::FontId::proportional(12.),text); y += 15.; }
        if v.show_cooldown && remaining > 0. {
            painter.text(Pos2::new(rect.center().x,y),egui::Align2::CENTER_TOP,format!("{remaining:.1}s"),egui::FontId::proportional(11.),text);
            let bar = Rect::from_min_max(Pos2::new(rect.left()+4.,rect.bottom()-5.),Pos2::new(rect.right()-4.,rect.bottom()-2.));
            painter.rect_filled(bar, 1., Color32::from_gray(80));
            painter.rect_filled(Rect::from_min_size(bar.min,Vec2::new(bar.width()*fraction,bar.height())),1.,rgb(v.selected_color));
        }
        if unaffordable || remaining > 0. { painter.rect_filled(rect, 5., Color32::from_black_alpha(90)); }
        painter.rect_stroke(rect,5.,Stroke::new(if selected {2_f32} else {1_f32}, if selected || response.hovered() {rgb(v.selected_color)} else {Color32::from_gray(105)}),StrokeKind::Inside);
        response.on_hover_text(name).clicked()
    }

}
impl eframe::App for Preview {
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        let now=Instant::now();let elapsed=now.duration_since(self.last).as_secs_f64().min(0.25);self.last=now;
        if let Some(session) = &mut self.session {
            if self.running && session.inventory.started() {
                if self.smooth_visuals { session.history.sync(&session.runtime.game); }
                if let Err(e) = session.runtime.game.advance_seconds_scripted(elapsed, 8, &session.runtime.lua) {
                    self.error = Some(e.to_string()); self.running = false;
                }
                if self.smooth_visuals { session.history.sync(&session.runtime.game); }
                else { session.history.reset(); }
            }
        }
        egui::TopBottomPanel::top("controls").show(ctx,|ui|{ui.horizontal(|ui|{if self.campaign_mode && ui.button("Back to levels").clicked(){self.return_requested=true;}ui.heading(s::PREVIEW);ui.label(self.path.display().to_string());if ui.button("Restart / reload").clicked(){self.reload(ctx);}let can_pause = self.session.as_ref().is_some_and(|s| s.inventory.started() && !s.runtime.game.scene().status().finished());
            if ui.add_enabled(can_pause, egui::Button::new(if self.running{"Pause"}else{"Play"})).clicked(){self.set_paused(self.running);} });
            if let Some(session)=&self.session {
                let snapshot=session.runtime.snapshot();
                ui.horizontal(|ui| {
                    ui.strong(format!("{}  |  {}", snapshot.scene, snapshot.status.as_str()));
                    ui.separator();
                    for (k,r) in &snapshot.resources {
                        ui.strong(format!("{k}: {}",r.amount));
                    }
                    ui.separator();
                    ui.label(format!("Time: {:.1}s", snapshot.scene_ticks as f64 / f64::from(snapshot.tick_hz)));
                    ui.checkbox(&mut self.debug_labels, "Debug labels");
                    ui.checkbox(&mut self.smooth_visuals, "Smooth visuals");
                });
                if let Some(doc)=&session.runtime.scene_document {
                    let total: u64=doc.source.waves.iter().flat_map(|w|w.spawns.iter()).map(|s|u64::from(s.count)).sum();
                    if total > 0 {
                        let pending=session.runtime.game.level_pending_spawns().unwrap_or(0) as u64;
                        let spawned=total.saturating_sub(pending);
                        ui.add(egui::ProgressBar::new((spawned as f32 / total as f32).clamp(0.,1.))
                            .text(format!("Scheduled arrivals: {spawned}/{total}")));
                    }
                }

            }
            // A reserved one-line status area prevents failed placement from resizing the board.
            let debug = self.session.as_ref().filter(|_| self.debug_labels).map(|s| {
                let v = s.runtime.snapshot(); format!("Tick {} | {} objects", v.tick, v.objects)
            });
            let message = self.error.as_deref().or_else(|| self.notice.as_ref().filter(|(_, t)| t.elapsed() < Duration::from_secs(3)).map(|(m, _)| m.as_str())).or(debug.as_deref()).unwrap_or("");
            let (r, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.), egui::Sense::hover());
            let color = if self.error.is_some() || self.notice.as_ref().is_some_and(|(_,t)| t.elapsed() < Duration::from_secs(3)) { Color32::from_rgb(220,90,70) } else { ui.visuals().text_color() };
            ui.painter().with_clip_rect(r).text(r.left_center(), egui::Align2::LEFT_CENTER, message, egui::FontId::proportional(13.), color);
            if !message.is_empty() { response.on_hover_text(message); }
        });
        let Some(session)=&mut self.session else{return;};
        let textures=&self.textures;
        let menu = session.runtime.scene_document.as_ref().map(|d| d.menu.clone()).unwrap_or_default();
        if !session.inventory.started() {
            egui::CentralPanel::default().frame(egui::Frame::default().fill(rgb(menu.panel_color)).inner_margin(egui::Margin::same(12))).show(ctx, |ui| {
                // Background is decorative and never takes pointer input.
                if let Some(t) = menu.background.as_ref().and_then(|p| textures.get(p)) {
                    let rect = ui.max_rect(); let size = t.size_vec2();
                    let fit = (rect.width()/size.x).min(rect.height()/size.y);
                    ui.painter().image(t.id(), Rect::from_center_size(rect.center(), size*fit), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.,1.)), Color32::WHITE);
                }
                egui::Frame::default().fill(rgb(menu.panel_color)).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                    menu_title(ui, &menu, &menu.choose_title);
                    ui.label(egui::RichText::new(format!("Selected {} / {}", session.inventory.selected().len(), session.inventory.slots())).color(rgb(menu.text_color)));
                    ui.label(egui::RichText::new(session.inventory.selected().join("  |  ")).color(rgb(menu.text_color)));
                });
                let ids=session.inventory.config.entities.clone();
                let available = (ui.available_height() - menu.button_height - 12.).max(0.);
                egui::ScrollArea::vertical().max_height(available).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing=Vec2::splat(session.inventory.config.view.gap);
                        for id in ids {
                            let selected=session.inventory.selected().contains(&id);
                            if Self::card_label(ui,&id,session,textures,selected,0.) {
                                match session.inventory.toggle(&id) { Ok(_) => self.notice=None, Err(e) => self.notice=Some((e.to_string(),Instant::now())) }
                            }
                        }
                    });
                });
                let enabled = session.inventory.selected().len()==session.inventory.slots();
                if menu_button(ui, &menu, &menu.start_label, enabled) {
                    match session.inventory.start() { Ok(_) => {self.notice=None; self.last=Instant::now();}, Err(e) => self.notice=Some((e.to_string(),Instant::now())) }
                }
            });
            ctx.request_repaint_after(Duration::from_millis(33)); return;
        }
        if !session.inventory.selected().is_empty() || session.inventory.config.shovel || session.inventory.config.view.interaction_tool.is_some() {
            let v = &session.inventory.config.view;
            let panel = match v.dock { InventoryDock::Top => egui::TopBottomPanel::top("cards"), InventoryDock::Bottom => egui::TopBottomPanel::bottom("cards") };
            let c = v.panel_color;
            panel.frame(egui::Frame::default().fill(Color32::from_rgb(c[0],c[1],c[2])).inner_margin(egui::Margin::same(6))).show(ctx, |ui| {
                egui::ScrollArea::horizontal().show(ui, |ui| { ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = session.inventory.config.view.gap;
                    for id in session.inventory.selected().to_vec() {
                        let seconds = session.inventory.remaining(&id, &session.runtime.game) as f64 / session.runtime.game.scene().tick_hz() as f64;
                        if Self::card_label(ui, &id, session, textures, session.card.as_ref()==Some(&id), seconds) { session.card=Some(id); session.shovel=false; session.interaction_tool=false; let _=session.runtime.game.remove_script_value(None,"pointer_aim"); }
                    }
                    if session.inventory.config.shovel {
                        let v = &session.inventory.config.view;
                        let icon = v.shovel_icon.as_ref().and_then(|p| textures.get(p));
                        if Self::draw_card(ui, v, textures, icon, "Shovel", None, session.shovel, 0., 0., false) { session.shovel = !session.shovel; session.card = None; session.interaction_tool=false; let _=session.runtime.game.remove_script_value(None,"pointer_aim"); }
                    }
                    // Borrow the view only after the card selection has been updated.
                    let v = &session.inventory.config.view;
                    if let Some(tool) = &v.interaction_tool {
                        let amount = session.runtime.game.scene().resources().balance(&tool.resource).map_or(0, |b| b.amount);
                        let capacity = session.runtime.game.scene().resources().balance(&tool.resource).map_or(0, |b| b.capacity);
                        let label = format!("{} {}/{}", tool.label, amount, capacity);
                        let icon = tool.icon.as_ref().and_then(|p| textures.get(p));
                        if Self::draw_card(ui, v, textures, icon, &label, None, session.interaction_tool, 0., 0., amount == 0) && amount > 0 {
                            session.interaction_tool = !session.interaction_tool; session.card = None; session.shovel = false; let _=session.runtime.game.remove_script_value(None,"pointer_aim");
                        }
                    }
                }); });
            });
        }
        egui::CentralPanel::default().show(ctx,|ui|{
            let (response,painter)=ui.allocate_painter(ui.available_size(),egui::Sense::click());let rect=response.rect.shrink(16.);
            if rect.width()<=1.||rect.height()<=1.{return;}
            painter.rect_filled(rect,4.,Color32::from_rgb(30,36,42));
            let grid=session.runtime.game.placement_grid().map(|g|*g.layout());
            let board = grid.as_ref().map(pvz2_engine::creator::FieldBounds::from_grid).unwrap_or_default();
            let doc = session.runtime.scene_document.as_ref();
            let background_bounds = doc.and_then(|s|s.background_bounds).unwrap_or(board);
            // Use the same world coordinates for the image, entities, and mouse picking.
            let full_view = board.union(background_bounds);
            let view = doc.map(|s|s.camera).unwrap_or_default().frame(full_view);
            let (left,top,width,height)=(view.left,view.top,view.width,view.height);
            let scale=(rect.width()/width).min(rect.height()/height);let size=Vec2::new(width*scale,height*scale);let world_rect=Rect::from_center_size(rect.center(),size);
            // Letterbox to the authored camera aspect ratio, even in an ultrawide window.
            // All world rendering and mouse picking share this exact viewport.
            let painter = painter.with_clip_rect(world_rect.intersect(rect));
            let screen=|x:f32,y:f32|Pos2::new(world_rect.left()+(x-left)*scale,world_rect.top()+(y-top)*scale);
            let world=|p:Pos2|((p.x-world_rect.left())/scale+left,(p.y-world_rect.top())/scale+top);
            let uv=Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.));
            if let Some(background)=doc.and_then(|s|s.background.as_ref()).and_then(|p|textures.get(p)) {
                let b=background_bounds;
                painter.image(background.id(),Rect::from_min_max(screen(b.left,b.top),screen(b.right(),b.bottom())),uv,Color32::WHITE);
            }
            // Project-authored cell auras are presentation only. Draw each covered cell
            // once, behind entities, so overlapping sources do not darken the board.
            if let Some(g) = grid {
                let game = &session.runtime.game;
                let mut covered = std::collections::BTreeSet::new();
                for object in game.object_snapshots() {
                    if object.lifecycle != pvz2_engine::LifecycleState::Active { continue; }
                    let Some(pos) = object.position else { continue; };
                    let Some(radius) = game.script_value(Some(object.id), "visual_aura_radius").and_then(|v| v.as_i64()) else { continue; };
                    let radius = radius.clamp(0, 16) as i32;
                    let col = ((pos.x-g.left())/g.cell_width()).floor() as i32;
                    let row = ((pos.y-g.top())/g.cell_height()).floor() as i32;
                    if col < 0 || col >= g.columns() || row < 0 || row >= g.rows() { continue; }
                    let rgb = game.script_value(Some(object.id), "visual_aura_color").and_then(|v|v.as_array());
                    let component = |n:usize, fallback:u8| rgb.and_then(|a|a.get(n)).and_then(|v|v.as_u64()).map_or(fallback,|v|v.min(255) as u8);
                    let color = Color32::from_rgba_unmultiplied(component(0,135),component(1,70),component(2,220),42);
                    let texture = game.script_value(Some(object.id), "visual_aura_texture").and_then(|v|v.as_str()).and_then(|path|textures.get(std::path::Path::new(path)));
                    for r in (row-radius).max(0)..=(row+radius).min(g.rows()-1) {
                        for c in (col-radius).max(0)..=(col+radius).min(g.columns()-1) {
                            if !covered.insert((c,r)) { continue; }
                            let x = g.left()+c as f32*g.cell_width(); let y = g.top()+r as f32*g.cell_height();
                            let cell = Rect::from_min_max(screen(x,y),screen(x+g.cell_width(),y+g.cell_height()));
                            painter.rect_filled(cell,0.,color);
                            if let Some(t) = texture { painter.image(t.id(),cell,uv,Color32::from_rgba_unmultiplied(255,255,255,135)); }
                        }
                    }
                }
            }
            if doc.is_none_or(|s|s.show_grid) { if let Some(g)=grid {
                // Draw grid lines, rather than one rectangle per cell.
                for col in 0..=g.columns().min(4096) { let x=g.left()+col as f32*g.cell_width(); painter.line_segment([screen(x,g.top()),screen(x,g.bottom())],Stroke::new(1_f32,Color32::from_gray(80))); }
                for row in 0..=g.rows().min(4096) { let y=g.top()+row as f32*g.cell_height(); painter.line_segment([screen(g.left(),y),screen(g.right(),y)],Stroke::new(1_f32,Color32::from_gray(80))); }
            }}
            // Authored cell markers and pointer target feedback are presentation only.
            if let Some(g)=grid {
                let game=&session.runtime.game;
                for row in 0..g.rows().min(256) { for col in 0..g.columns().min(256) {
                    if game.script_value(None,&format!("cell_marker_{row}_{col}")).is_some() {
                        if let Some(p)=g.center(pvz2_engine::GridPosition { row, column:col }) {
                            let p=screen(p.x,p.y); let r=(g.cell_width().min(g.cell_height())*scale*0.23).max(3.);
                            painter.circle_filled(p,r,Color32::from_rgba_unmultiplied(90,59,32,145));
                            painter.circle_stroke(p,r,Stroke::new(1.5_f32,Color32::from_rgb(224,188,115)));
                            painter.line_segment([p-Vec2::new(r*0.5,0.),p+Vec2::new(r*0.5,0.)],Stroke::new(2_f32,Color32::from_rgb(255,240,150)));
                            painter.line_segment([p-Vec2::new(0.,r*0.5),p+Vec2::new(0.,r*0.5)],Stroke::new(2_f32,Color32::from_rgb(255,240,150)));
                        }
                    }
                }}

            }
            // Project-declared layers, optional Y ordering and stable ID ties. PAM part order is preserved.
            let mut objects = session.runtime.game.object_snapshots();
            objects.sort_by(|a,b| {
                let clickable = |id| session.runtime.game.interaction_spec(id, "click").is_some_and(|s| s.enabled);
                let key = |o: &pvz2_engine::core::ObjectSnapshot| {
                    let e = o.definition.as_ref().and_then(|id| session.runtime.entities.get(id));
                    let layer = e.and_then(|e| e.render_layer.as_ref()).and_then(|name| session.runtime.manifest.render_layers.get(name));
                    let fallback = if o.projectile { "projectiles" } else if clickable(o.id) { "overlay" } else { "actors" };
                    let layer = layer.or_else(|| session.runtime.manifest.render_layers.get(fallback));
                    pvz2_engine::render_layers::RenderKey::new(layer, if clickable(o.id) { 1 } else { 0 }, o.position.map_or(0., |p| p.y), e.map_or(0, |e|e.z_index), o.id.0)
                };
                key(a).compare(&key(b))
            });
            // Keep the camera viewport clip for entities as well as the background.
            let projectile_visual = session.runtime.scene_document.as_ref().map(|s|s.projectile_visual.clone()).unwrap_or_default();
            let smoothing = self.smooth_visuals && self.running && session.runtime.game.scene().status() == SceneStatus::Running;
            let alpha = session.runtime.game.interpolation_alpha() as f32;
            for object in objects {
                let Some(mut pos) = object.position else { continue; };
                let previous = if smoothing { session.history.previous.get(&object.id.0) } else { None };
                let previous = previous.filter(|old| old.lifecycle == object.lifecycle);
                // One fixed-tick presentation delay; hit tests and damage still use current ECS coordinates.
                if let Some(old) = previous {
                    pos.x = old.position.x + (pos.x - old.position.x) * alpha;
                    pos.y = old.position.y + (pos.y - old.position.y) * alpha;
                }
                let p=screen(pos.x,pos.y);let definition=object.definition.as_deref().unwrap_or("projectile");let radius=(scale*14.).clamp(4.,32.);
                if object.projectile {
                    let r = projectile_visual.radius * scale;
                    if let Some(t) = projectile_visual.texture.as_ref().and_then(|p| textures.get(p)) {
                        let size = t.size_vec2(); let fit = size * (2. * r / size.x.max(size.y).max(1.));
                        painter.image(t.id(), Rect::from_center_size(p, fit), uv, Color32::WHITE);
                    } else { let c=projectile_visual.color; painter.circle_filled(p,r,Color32::from_rgb(c[0],c[1],c[2])); }
                    continue;
                }
                let entity = session.runtime.entities.get(definition);
                // Logic-only entities do not produce a sprite or a debug label.
                if entity.is_some_and(|e| !e.visual_visible) { continue; }
                let texture=entity.and_then(|e|e.texture.as_ref()).and_then(|p|textures.get(p));
                let mut animated=false;
                if let (Some(atlas),Some(parts))=(&session.runtime.atlas,session.runtime.game.draw_sprites(object.id)) {
                    // Blend only matching layers of the same logical clip. A new action,
                    // visibility change or loop wrap is displayed immediately, without ghost poses.
                    let interpolated;
                    let parts = if let Some(old) = previous.filter(|old| {
                        old.state.as_deref() == session.runtime.game.logical_animation_state(object.id)
                            && old.frame.zip(session.runtime.game.animation_state(object.id).map(|v|v.0))
                                .is_some_and(|(a,b)| b > a)
                            && old.parts.len() == parts.len()
                            && old.parts.iter().zip(parts).all(|(a,b)| a.resource_id == b.resource_id && a.layer_order == b.layer_order && a.sprite_path == b.sprite_path && a.additive == b.additive)
                    }) {
                        interpolated = pvz2_engine::visual::interpolate_draw_lists(&old.parts, parts, alpha);
                        interpolated.as_slice()
                    } else { parts };
                    let flipped=session.runtime.game.script_value(Some(object.id),"visual_flip_x").and_then(|v|v.as_bool()).unwrap_or(false);
                    let object_screen=|x,y|screen(if flipped {2.*pos.x-x} else {x},y);
                    match super::pam_view::draw(&painter, parts, atlas, textures, [pos.x,pos.y], entity.map_or(1.,|e|e.visual_scale), entity.map_or([0.,0.],|e|e.visual_origin), object_screen) {
                        Ok(_)=>animated=true, // Empty authored frames are valid.
                        Err(e)=>{self.error=Some(e);}
                    }
                }
                if !animated {
                    if let Some(t)=texture {
                        let extent=radius*2.5*entity.map_or(1.,|e|e.visual_scale);
                        let size=t.size_vec2();
                        painter.image(t.id(),Rect::from_center_size(p,size*(extent/size.x.max(size.y).max(1.))),uv,Color32::WHITE);
                    } else { painter.circle_filled(p,radius,Color32::from_rgb(86,153,142)); }
                }
                // Optional project-authored highlight: visual only, never influences combat.
                if object.lifecycle == pvz2_engine::LifecycleState::Active {
                    let game=&session.runtime.game;
                    let until=game.script_value(Some(object.id),"visual_highlight_until").and_then(|v|v.as_u64()).unwrap_or(0);
                    if until > game.tick_index() {
                        if let Some(rgb)=game.script_value(Some(object.id),"visual_highlight_color").and_then(|v|v.as_array()) {
                            if let [r,g,b]=rgb.as_slice() {
                                if let (Some(r),Some(g),Some(b))=(r.as_u64(),g.as_u64(),b.as_u64()) {
                                    painter.circle_stroke(p,radius*1.25,Stroke::new(2_f32,Color32::from_rgb(r.min(255) as u8,g.min(255) as u8,b.min(255) as u8)));
                                }
                            }
                        }
                    }
                }
                if self.debug_labels && !object.projectile{painter.text(p+Vec2::new(0.,radius+3.),egui::Align2::CENTER_TOP,definition,egui::FontId::monospace(11.),Color32::WHITE);if let (Some(hp),Some(max))=(object.health,object.max_health){if max>0.{let start=p+Vec2::new(-radius,-radius-5.);painter.line_segment([start,start+Vec2::new(2.*radius,0.)],Stroke::new(3_f32,Color32::DARK_GRAY));painter.line_segment([start,start+Vec2::new(2.*radius*(hp/max).clamp(0.,1.),0.)],Stroke::new(3_f32,Color32::LIGHT_GREEN));}}}
            }
            // The target indicator is drawn last, in world space, above the entities.
            if let (Some(g),Some(p))=(grid,response.hover_pos().filter(|p|world_rect.contains(*p))) {
                let (x,y)=world(p);
                if let Some(target)=pvz2_engine::creator::input::active_pointer_target(&session.runtime.game,full_view,x,y) {
                    let center=screen(target.position.x,target.position.y);
                    let r=(g.cell_width().min(g.cell_height())*scale*0.35).max(8.);
                    let color=Color32::from_rgb(255,155,97);
                    painter.circle_stroke(center,r,Stroke::new(4_f32,Color32::from_black_alpha(210)));
                    painter.circle_stroke(center,r,Stroke::new(2_f32,color));
                    for dir in [Vec2::new(1.,0.),Vec2::new(-1.,0.),Vec2::new(0.,1.),Vec2::new(0.,-1.)] {
                        painter.line_segment([center+dir*r*0.55,center+dir*r*1.15],Stroke::new(2_f32,color));
                    }
                    painter.circle_filled(center,2.,Color32::WHITE);
                }
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                session.card = None; session.shovel = false; session.interaction_tool = false;
                let _ = session.runtime.game.remove_script_value(None, "pointer_aim");
            }
            if response.hovered() && self.running && session.runtime.game.scene().status() == SceneStatus::Running
                && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary)) {
                if let Some(p) = ui.input(|i| i.pointer.interact_pos()).filter(|p| world_rect.contains(*p) && rect.contains(*p)) {
                    let (x,y) = world(p);
                    let radius = (scale*14.).clamp(4.,32.) * 1.25 / scale;
                    // A click target has priority over placement, even when a card is selected.
                    let entities = &session.runtime.entities;
                    // An already armed pointer action owns the next board click. Otherwise
                    // collectibles keep priority over selecting a manual launcher.
                    if !session.shovel && !session.interaction_tool && session.runtime.game.script_value(None,"pointer_aim").is_some() {
                        match pvz2_engine::creator::input::aim_at_with_bounds(&mut session.runtime.game,&session.runtime.lua,full_view,x,y,radius,|id|entities.get(id).and_then(|e|e.click_radius)) {
                            Ok(true) => { session.card=None; self.notice=None; return; },
                            Ok(false) => {}, Err(e) => { self.error=Some(e.to_string()); return; }
                        }
                    }
                    match pvz2_engine::creator::input::click_at_with_radius(&mut session.runtime.game, &session.runtime.lua, x, y, radius,
                        |id| entities.get(id).and_then(|e| e.click_radius)) {
                        Ok(true) => self.notice = None,
                        Err(e) => self.error = Some(e.to_string()),
                        Ok(false) => {
                            if !session.shovel && !session.interaction_tool {
                                match pvz2_engine::creator::input::aim_at_with_bounds(&mut session.runtime.game,&session.runtime.lua,full_view,x,y,radius,|id|entities.get(id).and_then(|e|e.click_radius)) {
                                    Ok(true) => { session.card=None; self.notice=None; return; },
                                    Ok(false) => {}, Err(e) => { self.error=Some(e.to_string()); return; }
                                }
                            }
                            if let Some(cell) = grid.and_then(|g| g.cell_at(x,y)) {
                            if session.interaction_tool {
                                match session.inventory.use_interaction_tool(&mut session.runtime.game, &session.runtime.lua, cell) {
                                    Ok(true) => { session.interaction_tool = false; self.notice = None; },
                                    Ok(false) => self.notice = Some(("Cannot use resource here".into(), Instant::now())),
                                    Err(e) => self.error = Some(e.to_string()),
                                }
                            } else if session.shovel {
                                match session.inventory.shovel(&mut session.runtime.game, cell) {
                                    Ok(_) => self.notice = None, Err(e) => self.notice = Some((e.to_string(), Instant::now())),
                                }
                            } else if let Some(card) = &session.card {
                                match session.inventory.place(&mut session.runtime.game, card, cell) {
                                    Ok(_) => self.notice = None, Err(e) => self.notice = Some((e.to_string(), Instant::now())),
                                }
                            }
                            }
                        },
                    }
                }
            }
        });
        // Floating menus do not take space from CentralPanel or change world scale.
        let status = session.runtime.game.scene().status();
        if status != SceneStatus::Running {
            let title = match status { SceneStatus::Paused => &menu.pause_title, SceneStatus::Victory => &menu.victory_title, SceneStatus::Defeat => &menu.defeat_title, SceneStatus::Running => unreachable!() };
            let mut resume = false; let mut restart = false;
            egui::Window::new("Scene menu").id(egui::Id::new("scene_menu"))
                .title_bar(false).resizable(false).collapsible(false).movable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(egui::Frame::default().fill(rgb(menu.panel_color)).inner_margin(egui::Margin::same(16)))
                .show(ctx, |ui| {
                    menu_title(ui, &menu, title);
                    if status == SceneStatus::Paused { resume = menu_button(ui, &menu, &menu.resume_label, true); }
                    restart = menu_button(ui, &menu, &menu.restart_label, true);
                    if self.campaign_mode && menu_button(ui, &menu, "Back to levels", true) { self.return_requested = true; }
                });
            if resume { self.set_paused(false); } else if restart { self.reload(ctx); }
        }
        ctx.request_repaint_after(Duration::from_millis(16));
    }
}

fn rgb(c: [u8;3]) -> Color32 { Color32::from_rgb(c[0], c[1], c[2]) }
fn menu_title(ui: &mut egui::Ui, menu: &MenuView, title: &str) {
    ui.label(egui::RichText::new(title).size(menu.title_size).strong().color(rgb(menu.text_color)));
}
fn menu_button(ui: &mut egui::Ui, menu: &MenuView, title: &str, enabled: bool) -> bool {
    let b = egui::Button::new(egui::RichText::new(title).color(rgb(menu.button_text_color)))
        .fill(rgb(menu.button_color)).min_size(Vec2::new(menu.button_width, menu.button_height));
    ui.add_enabled(enabled, b).clicked()
}

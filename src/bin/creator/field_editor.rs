//! Interactive grid calibration over the imported image. The scene draft remains
//! the sole owner of authored coordinates; no runtime state is changed here.
use super::asset_browser::LoadedTexture;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, StrokeKind, Vec2};
use pvz2_engine::creator::{self, FieldBounds, scene_edit::{GridDraft, SceneDraft}};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct FieldEditor {
    texture: Option<(PathBuf, Result<LoadedTexture,String>)>,
    start: Option<[f32;2]>,
    move_grid: bool,
    import_path: String,
    error: Option<String>,
}
impl FieldEditor {
    pub fn ui(&mut self, ui: &mut egui::Ui, root: &Path, draft: &mut SceneDraft) {
        ui.heading("Field layout");
        ui.horizontal(|ui| {
            ui.label("Background");
            let name=draft.document.background.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||"None".into());
            egui::ComboBox::from_id_salt("field_background").selected_text(name).show_ui(ui,|ui| {
                if ui.selectable_label(draft.document.background.is_none(),"None").clicked() { draft.document.background=None; self.start=None; }
                if let Ok(paths)=creator::list_files(root,"assets",None) {
                    for p in paths.into_iter().filter(|p|super::asset_browser::is_image(p)) {
                        if ui.selectable_label(draft.document.background.as_ref()==Some(&p),p.display().to_string()).clicked() { draft.document.background=Some(p); self.start=None; }
                    }
                }
            });
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("External PNG/JPEG path"); ui.text_edit_singleline(&mut self.import_path);
            if ui.button("Import background").clicked() {
                let path=PathBuf::from(self.import_path.trim().trim_matches('"'));
                let result=(|| -> Result<PathBuf,String> {
                    if !super::asset_browser::is_image(&path) { return Err("Choose a PNG or JPEG image".into()); }
                    if std::fs::metadata(&path).map_err(|e|e.to_string())?.len()>64*1024*1024 { return Err("Image exceeds 64 MiB".into()); }
                    let reader=image::ImageReader::open(&path).map_err(|e|e.to_string())?.with_guessed_format().map_err(|e|e.to_string())?;
                    let (w,h)=reader.into_dimensions().map_err(|e|e.to_string())?;
                    if w==0 || h==0 || w>8192 || h>8192 || u64::from(w)*u64::from(h)>32_000_000 { return Err("Image dimensions exceed preview limit".into()); }
                    if !root.join("assets/textures").exists() { creator::assets::create_asset_folder(root,Path::new("assets"),"textures").map_err(|e|e.to_string())?; }
                    creator::assets::import_asset(root,Path::new("assets/textures"),&path).map_err(|e|e.to_string())
                })();
                match result { Ok(p)=>{draft.document.background=Some(p); self.texture=None; self.start=None; self.error=None; self.import_path.clear();}, Err(e)=>self.error=Some(e) }
            }
        });
        if let Some(e)=&self.error { ui.colored_label(Color32::LIGHT_RED,e); }
        ui.checkbox(&mut draft.document.show_grid,"Show grid in game");
        let mut enabled=draft.grid.is_some();
        if ui.checkbox(&mut enabled,"Enable placement grid").changed() { draft.grid=enabled.then(GridDraft::default); }
        let Some(g)=draft.grid.as_mut() else { ui.small("Enable the placement grid first."); return; };
        ui.horizontal(|ui| { ui.label("Columns / rows"); ui.add(egui::DragValue::new(&mut g.columns).range(1..=4096)); ui.add(egui::DragValue::new(&mut g.rows).range(1..=4096)); });
        ui.horizontal(|ui| { ui.label("Grid left / top"); ui.add(egui::DragValue::new(&mut g.left)); ui.add(egui::DragValue::new(&mut g.top)); });
        ui.horizontal(|ui| { ui.label("Cell width / height"); ui.add(egui::DragValue::new(&mut g.cell_width).range(0.01..=100000.)); ui.add(egui::DragValue::new(&mut g.cell_height).range(0.01..=100000.)); });
        let grid_bounds=FieldBounds{left:g.left,top:g.top,width:g.cell_width*g.columns as f32,height:g.cell_height*g.rows as f32};
        let mut explicit=draft.document.background_bounds.is_some();
        if ui.checkbox(&mut explicit,"Independent background bounds").changed() {
            draft.document.background_bounds=explicit.then_some(grid_bounds);
        }
        if let Some(path)=&draft.document.background {
            if self.texture.as_ref().is_none_or(|(old,_)|old!=path) { self.texture=Some((path.clone(),super::asset_browser::load_texture(ui.ctx(),root,path,false))); }
        } else { self.texture=None; }
        if ui.button("Reload background image").clicked() { self.texture=None; self.start=None; }
        let image=self.texture.as_ref().and_then(|(_,t)|t.as_ref().ok());
        if let Some((_,Err(e)))=&self.texture { ui.colored_label(Color32::LIGHT_RED,e); }
        if let Some(b)=&mut draft.document.background_bounds {
            ui.horizontal(|ui| { ui.label("Image left / top"); ui.add(egui::DragValue::new(&mut b.left)); ui.add(egui::DragValue::new(&mut b.top)); });
            ui.horizontal(|ui| { ui.label("Image width / height"); ui.add(egui::DragValue::new(&mut b.width).range(0.01..=100000.)); ui.add(egui::DragValue::new(&mut b.height).range(0.01..=100000.)); });
            if let Some(t)=image { if ui.button("Fit image aspect ratio (keep width)").clicked() { let sz=t.size_vec2(); b.height=b.width*sz.y/sz.x; } }
        }
        // Freeze the old image rectangle when the user first draws a grid, so
        // editing the planting area cannot move/scale the reference image.
        let bounds=draft.document.background_bounds.unwrap_or(grid_bounds);
        if bounds.validate().is_err() || grid_bounds.validate().is_err() || g.columns<1 || g.rows<1 { ui.colored_label(Color32::LIGHT_RED,"Invalid geometry"); return; }
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.move_grid,false,"Align image to existing grid");
            ui.selectable_value(&mut self.move_grid,true,"Move / resize grid");
        });
        ui.small(if self.move_grid { "Drag opposite corners to change planting geometry. Existing world positions stay unchanged." } else { "Drag opposite corners of the lawn in the image. The image is fitted around the existing grid; gameplay coordinates stay unchanged." });
        let aspect=bounds.width/bounds.height;
        let w=ui.available_width().min(760.).max(1.);
        let h=(w/aspect).min(370.).max(1.);
        let size=Vec2::new((h*aspect).min(w).max(1.),h);
        let (response,painter)=ui.allocate_painter(size,egui::Sense::drag());
        let rect=response.rect;
        painter.rect_filled(rect,0.,Color32::from_rgb(30,36,42));
        if let Some(t)=image { painter.image(t.id(),rect,Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.)),Color32::WHITE); }
        let screen=|x:f32,y:f32| Pos2::new(rect.left()+(x-bounds.left)/bounds.width*rect.width(),rect.top()+(y-bounds.top)/bounds.height*rect.height());
        let normalized=|p:Pos2|[(p.x-rect.left())/rect.width(),(p.y-rect.top())/rect.height()];
        let painter=painter.with_clip_rect(rect);
        let paint_grid=|b:FieldBounds, columns:i32,rows:i32,color:Color32| {
            let a=screen(b.left,b.top); let z=screen(b.right(),b.bottom());
            painter.rect_stroke(Rect::from_min_max(a,z),0.,Stroke::new(2_f32,color),StrokeKind::Inside);
            for c in 1..columns.min(4096) { let x=b.left+b.width*c as f32/columns as f32; painter.line_segment([screen(x,b.top),screen(x,b.bottom())],Stroke::new(1_f32,color)); }
            for r in 1..rows.min(4096) { let y=b.top+b.height*r as f32/rows as f32; painter.line_segment([screen(b.left,y),screen(b.right(),y)],Stroke::new(1_f32,color)); }
        };
        paint_grid(grid_bounds,g.columns,g.rows,Color32::from_rgb(100,205,255));
        if response.drag_started() { self.start=ui.input(|i|i.pointer.press_origin()).or_else(||response.interact_pointer_pos()).map(normalized); }
        if let (Some(a),Some(p))=(self.start,response.interact_pointer_pos().or_else(||ui.input(|i|i.pointer.latest_pos()))) {
            if let Ok(b)=bounds.selection(a,normalized(p)) {
                paint_grid(b,g.columns,g.rows,Color32::YELLOW);
                if response.drag_stopped() {
                    if self.move_grid { apply_selection(g,b); draft.document.background_bounds=Some(bounds); self.error=None; }
                    else { match grid_bounds.align_image(a,normalized(p)) { Ok(fitted)=>{draft.document.background_bounds=Some(fitted); self.error=None;}, Err(e)=>self.error=Some(e.to_string()) } }
                }
            }
        }
        if response.drag_stopped() || !ui.input(|i|i.pointer.primary_down()) { self.start=None; }
        ui.small(format!("Grid: {} x {} | origin {:.2}, {:.2} | cell {:.2} x {:.2}",g.columns,g.rows,g.left,g.top,g.cell_width,g.cell_height));
        ui.small("Move / resize grid does not move existing spawns, defeat boundaries or objects automatically.");
    }
}
fn apply_selection(g:&mut GridDraft,b:FieldBounds) { g.left=b.left; g.top=b.top; g.cell_width=b.width/g.columns as f32; g.cell_height=b.height/g.rows as f32; }

//! Egui adapter for a reusable canvas; input and hit testing are independent of
//! campaign content. The caller paints arbitrary background and item layers.
use eframe::egui::{self, Pos2, Rect, Vec2, Color32};
use pvz2_engine::ui_canvas::{CanvasView, CanvasItem, ScrollCanvas, hit_test};

pub struct Frame<'a> {
    pub painter: &'a egui::Painter,
    pub rect: Rect,
    pub view: CanvasView,
    pub offset: [f32; 2],
}
impl Frame<'_> {
    pub fn point(&self, pos: [f32; 2]) -> Pos2 {
        let p = self.view.to_view(pos, self.offset);
        self.rect.min + Vec2::new(p[0], p[1])
    }
    pub fn item_rect(&self, item: CanvasItem) -> Rect {
        Rect::from_center_size(self.point(item.center), Vec2::new(item.size[0], item.size[1]) * self.view.scale)
    }
}
pub fn show(ui: &mut egui::Ui, state: &mut ScrollCanvas, content: [f32; 2], scale: Option<f32>, items: &[CanvasItem],
            enabled: impl Fn(usize) -> bool,
            paint: impl FnOnce(&Frame<'_>, Option<usize>, Option<usize>)) -> Option<usize> {
    let size = Vec2::new(ui.available_width().max(1.), (ui.available_height() - 34.).max(1.));
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let view = match scale { Some(scale)=>CanvasView::new(content,[size.x,size.y],scale), None=>CanvasView::fit_height(content,[size.x,size.y]) };
    state.clamp(&view);
    if state.selected.is_none() { state.selected = items.iter().enumerate().find(|(i,_)| enabled(*i)).map(|(i,_)| i); }
    if response.hovered() {
        let d = ui.input(|i| i.smooth_scroll_delta);
        let max = view.max_offset();
        // Wheel follows the scrollable axis; trackpads can pan both axes.
        let delta = if max[1] == 0. && d.x.abs() < 0.01 { [-d.y,0.] } else { [-d.x,-d.y] };
        state.scroll(&view, delta);
    }
    if response.dragged() {
        let delta = ui.input(|i| i.pointer.delta());
        state.drag(&view,[delta.x,delta.y]);
    }
    let mut activate = None;
    if response.has_focus() || response.hovered() {
        let delta = ui.input(|i| i.key_pressed(egui::Key::ArrowRight) as i32 - i.key_pressed(egui::Key::ArrowLeft) as i32);
        if delta != 0 && !items.is_empty() {
            let n = (state.selected.unwrap_or(0) as i64 + i64::from(delta)).clamp(0, items.len() as i64 - 1) as usize;
            state.selected = Some(n); state.reveal(&view,items[n]);
        }
        let dy = ui.input(|i| i.key_pressed(egui::Key::ArrowDown) as i32 - i.key_pressed(egui::Key::ArrowUp) as i32);
        if dy != 0 { state.scroll(&view,[0.,dy as f32 * 100.]); }
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) { activate = state.selected.filter(|n| *n < items.len() && enabled(*n)); }
    }
    if state.advance(&view, ui.input(|i| i.stable_dt)) { ui.ctx().request_repaint(); }
    let hovered = if response.hovered() {
        ui.input(|i| i.pointer.hover_pos()).and_then(|p| {
            let q = p - rect.min;
            hit_test(items,view.to_content([q.x,q.y],state.offset))
        })
    } else { None };
    if response.clicked() {
        response.request_focus();
        if let Some(n) = hovered { state.selected=Some(n); if enabled(n) { activate=Some(n); } }
    }
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    paint(&Frame{painter:&painter,rect,view,offset:state.offset},state.selected,hovered);
    let max=view.max_offset();
    // Navigation remains available even without a mouse wheel.
    ui.horizontal(|ui| {
        if ui.button("◀").clicked() { state.scroll(&view,[-size.x*0.65,0.]); ui.ctx().request_repaint(); }
        let width=(ui.available_width()-40.-ui.spacing().item_spacing.x).max(1.);
        let (track,drag)=ui.allocate_exact_size(Vec2::new(width,24.),egui::Sense::click_and_drag());
        let rail=Rect::from_center_size(track.center(),Vec2::new(track.width(),8.));
        ui.painter().rect_filled(rail,4.,Color32::from_black_alpha(160));
        let fraction=(size.x/(content[0]*view.scale)).clamp(0.,1.);
        let thumb=(rail.width()*fraction).max(8_f32.min(rail.width()));
        let travel=(rail.width()-thumb).max(0.);
        if max[0]>0. && travel>0. && (drag.clicked() || drag.dragged()) {
            if let Some(p)=drag.interact_pointer_pos() {
                state.offset[0]=((p.x-rail.left()-thumb*0.5)/travel).clamp(0.,1.)*max[0];
                state.target[0]=state.offset[0];ui.ctx().request_repaint();
            }
        }
        let x=if max[0]>0. {state.offset[0]/max[0]*travel}else{0.};
        ui.painter().rect_filled(Rect::from_min_size(rail.min+Vec2::new(x,0.),Vec2::new(thumb,8.)),4.,Color32::from_rgb(166,192,112));
        if ui.button("▶").clicked() { state.scroll(&view,[size.x*0.65,0.]); ui.ctx().request_repaint(); }
    });
    activate
}

//! Egui adapter for the generic list model. Children are painted into clipped
//! rectangles; click activation is distinct from a drag. No campaign knowledge.
use eframe::egui::{self, Color32, Rect, Vec2, Stroke};
use pvz2_engine::ui_list::{Orientation, ScrollList};

pub fn show(ui: &mut egui::Ui, state: &mut ScrollList, orientation: Orientation,
            count: usize, item: Vec2, spacing: f32, enabled: impl Fn(usize)->bool,
            paint: impl Fn(&egui::Painter, Rect, usize, bool, bool)) -> Option<usize> {
    let horizontal = orientation == Orientation::Horizontal;
    let axis = |v: Vec2| if horizontal { v.x } else { v.y };
    let size = if horizontal { Vec2::new(ui.available_width().max(1.), item.y) }
               else { Vec2::new(item.x.min(ui.available_width()), ui.available_height().max(1.) - 28.) };
    let size = Vec2::new(size.x.max(1.), size.y.max(1.));
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let viewport = axis(rect.size());
    if count > 0 && state.selected.is_none() { state.selected = Some(0); }
    let step = axis(item) + spacing;
    let max = ScrollList::max_offset(count, axis(item), spacing, viewport);
    let pad = ScrollList::centered_padding(count, axis(item), spacing, viewport);
    state.scroll(0., max);
    if response.hovered() {
        let delta = ui.input(|i| i.smooth_scroll_delta);
        let d = if horizontal && delta.x.abs() < 0.01 { delta.y } else { axis(delta) };
        state.scroll(-d, max);
    }
    if response.dragged() { state.scroll(-axis(ui.input(|i| i.pointer.delta())), max); }
    let mut activate = None;
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let first = (state.offset / step).floor().max(0.) as usize;
    let last = (((state.offset + viewport) / step).ceil() as usize).min(count);
    for index in first.min(count)..last {
        let at = pad + index as f32 * step - state.offset;
        let r = Rect::from_min_size(rect.min + if horizontal { Vec2::new(at,0.) } else { Vec2::new(0.,at) }, item);
        let hovered = response.hovered() && ui.input(|i| i.pointer.hover_pos().is_some_and(|p| r.intersect(rect).contains(p)));
        paint(&painter, r, index, state.selected == Some(index), hovered);
        if response.clicked() && hovered { response.request_focus(); state.selected = Some(index); if enabled(index) { activate = Some(index); } }
    }
    if max > 0. {
        ui.add_space(8.);
        ui.horizontal(|ui| {
            if arrow(ui, horizontal, false, state.offset > 0.) { state.scroll(-step, max); }
            let width = (ui.available_width() - 40. - ui.spacing().item_spacing.x).max(1.);
            let (track, drag) = ui.allocate_exact_size(Vec2::new(width,32.),egui::Sense::click_and_drag());
            let rail = Rect::from_center_size(track.center(),Vec2::new(track.width(),8.));
            let extent = ScrollList::content_extent(count,axis(item),spacing);
            let thumb_width=(rail.width()*viewport/extent).clamp(8_f32.min(rail.width()),rail.width());
            let travel=(rail.width()-thumb_width).max(0.);
            if (drag.clicked() || drag.dragged()) && travel>0. {
                if let Some(pos)=drag.interact_pointer_pos() {
                    state.offset=((pos.x-rail.left()-thumb_width*0.5)/travel).clamp(0.,1.)*max;
                }
            }
            let p=ui.painter();p.rect_filled(rail,4.,Color32::from_black_alpha(145));
            let thumb=Rect::from_min_size(rail.min+Vec2::new(state.offset/max*travel,0.),Vec2::new(thumb_width,8.));
            p.rect_filled(thumb,4.,if drag.hovered() || drag.dragged() { Color32::from_rgb(251,218,131) } else { Color32::from_rgb(166,192,112) });
            if arrow(ui, horizontal, true, state.offset < max) { state.scroll(step,max); }
        });
    }
    if response.has_focus() || response.hovered() {
        let (prev,next) = if horizontal {(egui::Key::ArrowLeft,egui::Key::ArrowRight)} else {(egui::Key::ArrowUp,egui::Key::ArrowDown)};
        let delta = ui.input(|i| i.key_pressed(next) as i32 - i.key_pressed(prev) as i32);
        if delta != 0 && count > 0 {
            let n = (state.selected.unwrap_or(0) as i64 + i64::from(delta)).clamp(0, count as i64 - 1) as usize;
            state.selected = Some(n); state.reveal(n,axis(item),spacing,viewport,max);
        }
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) { if let Some(n) = state.selected.filter(|n| *n < count && enabled(*n)) { activate = Some(n); } }
    }
    activate
}

/// Draw a compact, skin-neutral arrow rather than a numeric editor widget.
fn arrow(ui:&mut egui::Ui,horizontal:bool,forward:bool,enabled:bool)->bool {
    let (r,response)=ui.allocate_exact_size(Vec2::new(40.,32.),if enabled {egui::Sense::click()} else {egui::Sense::hover()});
    let p=ui.painter();
    p.rect_filled(r,9.,if enabled && response.hovered() {Color32::from_rgb(94,119,61)} else {Color32::from_black_alpha(110)});
    let sign=if forward {1.}else{-1.};
    let dir=if horizontal {Vec2::new(sign,0.)} else {Vec2::new(0.,sign)};
    let perpendicular=Vec2::new(-dir.y,dir.x);
    let c=r.center();let tip=c+dir*5.;let tail=c-dir*4.;
    let stroke=Stroke::new(2.5_f32,if enabled {Color32::WHITE} else {Color32::from_gray(100)});
    p.line_segment([tail+perpendicular*6.,tip],stroke);p.line_segment([tip,tail-perpendicular*6.],stroke);
    enabled && response.clicked()
}

//! Renderer-independent 2D viewport. Coordinates belong to the content, not to
//! the window; camera state can be retained while another screen is active.
#[derive(Clone, Copy, Debug)]
pub struct CanvasView {
    pub content: [f32; 2],
    pub viewport: [f32; 2],
    pub scale: f32,
}
impl CanvasView {
    /// Explicit scale enables two-dimensional panning of arbitrary large content.
    pub fn new(content: [f32; 2], viewport: [f32; 2], scale: f32) -> Self {
        Self { content, viewport, scale: if scale.is_finite() { scale.clamp(0.05, 8.) } else { 1. } }
    }
    /// Fit content height, without enlarging it beyond its authored size.
    pub fn fit_height(content: [f32; 2], viewport: [f32; 2]) -> Self {
        Self::new(content, viewport, (viewport[1] / content[1].max(1.)).min(1.))
    }
    pub fn max_offset(&self) -> [f32; 2] {
        std::array::from_fn(|i| (self.content[i] - self.viewport[i] / self.scale).max(0.))
    }
    pub fn padding(&self) -> [f32; 2] {
        std::array::from_fn(|i| ((self.viewport[i] - self.content[i] * self.scale) * 0.5).max(0.))
    }
    pub fn to_view(&self, point: [f32; 2], offset: [f32; 2]) -> [f32; 2] {
        let pad = self.padding();
        std::array::from_fn(|i| (point[i] - offset[i]) * self.scale + pad[i])
    }
    pub fn to_content(&self, point: [f32; 2], offset: [f32; 2]) -> [f32; 2] {
        let pad = self.padding();
        std::array::from_fn(|i| (point[i] - pad[i]) / self.scale + offset[i])
    }
}
#[derive(Clone, Copy, Debug)]
pub struct CanvasItem {
    pub center: [f32; 2],
    pub size: [f32; 2],
}
impl CanvasItem {
    pub fn contains(&self, point: [f32; 2]) -> bool {
        (0..2).all(|i| (point[i] - self.center[i]).abs() <= self.size[i] * 0.5)
    }
}
/// Last painted item wins in an overlap, matching normal UI stacking.
pub fn hit_test(items: &[CanvasItem], point: [f32; 2]) -> Option<usize> {
    items.iter().rposition(|item| item.contains(point))
}
#[derive(Clone, Debug, Default)]
pub struct ScrollCanvas {
    pub offset: [f32; 2],
    pub target: [f32; 2],
    pub selected: Option<usize>,
}
impl ScrollCanvas {
    pub fn clamp(&mut self, view: &CanvasView) {
        let max = view.max_offset();
        for i in 0..2 {
            self.offset[i] = self.offset[i].clamp(0., max[i]);
            self.target[i] = self.target[i].clamp(0., max[i]);
        }
    }
    /// Smooth wheel/keyboard scrolling; deltas are in screen pixels.
    pub fn scroll(&mut self, view: &CanvasView, delta: [f32; 2]) {
        for i in 0..2 { self.target[i] += delta[i] / view.scale; }
        self.clamp(view);
    }
    /// Direct dragging keeps the content attached to the pointer.
    pub fn drag(&mut self, view: &CanvasView, delta: [f32; 2]) {
        for i in 0..2 { self.offset[i] -= delta[i] / view.scale; }
        self.target = self.offset;
        self.clamp(view);
    }
    pub fn reveal(&mut self, view: &CanvasView, item: CanvasItem) {
        for i in 0..2 { self.target[i] = item.center[i] - view.viewport[i] / (2. * view.scale); }
        self.clamp(view);
    }
    /// Returns true while a further repaint is required.
    pub fn advance(&mut self, view: &CanvasView, seconds: f32) -> bool {
        self.clamp(view);
        let blend = 1. - (-seconds.clamp(0., 0.1) * 15.).exp();
        for i in 0..2 {
            let delta = self.target[i] - self.offset[i];
            if delta.abs() * view.scale < 0.25 { self.offset[i] = self.target[i]; }
            else { self.offset[i] += delta * blend; }
        }
        self.offset != self.target
    }
}

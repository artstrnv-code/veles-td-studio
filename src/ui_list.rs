//! Reusable, renderer-independent scrolling list geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation { Horizontal, Vertical }
#[derive(Clone, Debug, Default)]
pub struct ScrollList { pub offset: f32, pub selected: Option<usize> }
impl ScrollList {
    pub fn content_extent(count: usize, item_size: f32, spacing: f32) -> f32 {
        (count as f32 * (item_size + spacing) - if count == 0 { 0. } else { spacing }).max(0.)
    }
    pub fn centered_padding(count:usize,item_size:f32,spacing:f32,viewport:f32) -> f32 {
        ((viewport-Self::content_extent(count,item_size,spacing))*0.5).max(0.)
    }
    pub fn max_offset(count: usize, item_size: f32, spacing: f32, viewport: f32) -> f32 {
        (Self::content_extent(count,item_size,spacing) - viewport).max(0.)
    }
    pub fn scroll(&mut self, delta: f32, max: f32) { self.offset = (self.offset + delta).clamp(0., max.max(0.)); }
    pub fn reveal(&mut self, index: usize, item_size: f32, spacing: f32, viewport: f32, max: f32) {
        let start = index as f32 * (item_size + spacing);
        if start < self.offset { self.offset = start; }
        if start + item_size > self.offset + viewport { self.offset = start + item_size - viewport; }
        self.scroll(0., max);
    }
}

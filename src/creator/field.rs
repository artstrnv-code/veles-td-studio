//! Independent image and placement bounds, shared by preview and authoring tools.
use serde::{Deserialize, Serialize};
use crate::{GameError, placement::GridLayout};
use super::invalid;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldBounds { pub left: f32, pub top: f32, pub width: f32, pub height: f32 }
impl FieldBounds {
    pub fn validate(self) -> Result<Self, GameError> {
        if ![self.left,self.top,self.width,self.height,self.right(),self.bottom()].iter().all(|v|v.is_finite() && v.abs() <= 10_000_000.) || self.width < 0.01 || self.height < 0.01 || self.right() <= self.left || self.bottom() <= self.top {
            return Err(invalid("field bounds must be finite, positive and representable"));
        }
        Ok(self)
    }
    pub fn right(self) -> f32 { self.left + self.width }
    pub fn bottom(self) -> f32 { self.top + self.height }
    pub fn from_grid(g: &GridLayout) -> Self { Self { left:g.left(), top:g.top(), width:g.right()-g.left(), height:g.bottom()-g.top() } }
    pub fn union(self, other: Self) -> Self {
        let left=self.left.min(other.left); let top=self.top.min(other.top);
        Self { left,top,width:self.right().max(other.right())-left,height:self.bottom().max(other.bottom())-top }
    }
    /// Position and size an image so a selected normalized region exactly
    /// covers an existing grid. Gameplay geometry remains unchanged.
    pub fn align_image(self, a:[f32;2], b:[f32;2]) -> Result<Self,GameError> {
        let unit=Self{left:0.,top:0.,width:1.,height:1.}.selection(a,b)?;
        self.validate()?;
        let width=self.width/unit.width; let height=self.height/unit.height;
        Self{left:self.left-unit.left*width,top:self.top-unit.top*height,width,height}.validate()
    }
    /// Convert two normalized image positions into a world-aligned planting area.
    /// Selection is clamped to the image, and either drag direction is accepted.
    pub fn selection(self, a:[f32;2], b:[f32;2]) -> Result<Self,GameError> {
        self.validate()?;
        if !a.iter().chain(b.iter()).all(|v|v.is_finite()) { return Err(invalid("invalid field selection")); }
        let x=a[0].min(b[0]).clamp(0.,1.); let y=a[1].min(b[1]).clamp(0.,1.);
        let r=a[0].max(b[0]).clamp(0.,1.); let d=a[1].max(b[1]).clamp(0.,1.);
        Self { left:self.left+x*self.width,top:self.top+y*self.height,width:(r-x)*self.width,height:(d-y)*self.height }.validate()
    }
}
impl Default for FieldBounds { fn default() -> Self { Self {left:-320.,top:-200.,width:640.,height:400.} } }

/// Presentation-only camera. The world, placement grid and simulation remain unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CameraView { pub zoom: f32, pub offset: [f32; 2] }
impl Default for CameraView {
    fn default() -> Self { Self { zoom: 1., offset: [0., 0.] } }
}
impl CameraView {
    pub fn validate(self) -> Result<Self, GameError> {
        if !(0.5..=3.).contains(&self.zoom) || !self.offset.iter().all(|v| v.is_finite() && v.abs() <= 1_000_000.) {
            return Err(invalid("invalid camera zoom or offset"));
        }
        Ok(self)
    }
    /// World rectangle shown by the camera; positive offset moves the camera right/down.
    pub fn frame(self, bounds: FieldBounds) -> FieldBounds {
        let width = bounds.width / self.zoom;
        let height = bounds.height / self.zoom;
        FieldBounds { left: bounds.left + (bounds.width-width)*0.5 + self.offset[0],
            top: bounds.top + (bounds.height-height)*0.5 + self.offset[1], width, height }
    }
}
impl FieldBounds {
    /// Half-open bounds, matching the grid's edge convention.
    pub fn contains(self, x:f32, y:f32) -> bool {
        x.is_finite() && y.is_finite() && x>=self.left && x<self.right() && y>=self.top && y<self.bottom()
    }
}

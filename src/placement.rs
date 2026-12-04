//! Optional, headless placement toolkit. Occupancy is logical, not physics.
//! A grid owns its layers and placements; no game-specific rules or ECS IDs.
use std::collections::{BTreeMap, BTreeSet};
use crate::{GridPosition, WorldPosition, api::ObjectId};
use thiserror::Error;

/// Limit geometry validation and prevent accidental enormous grids.
pub const MAX_GRID_AXIS: i32 = 4096;
/// Limit the work of a single placement operation, not total grid occupancy.
pub const MAX_FOOTPRINT_CELLS: i64 = 65_536;

type CellKey = (i32, i32); // row, column: stable row-major ordering
fn key(cell: GridPosition) -> CellKey { (cell.row, cell.column) }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum PlacementError {
    #[error("invalid grid geometry")]
    InvalidGrid,
    #[error("invalid or duplicate layer")]
    InvalidLayer,
    #[error("unknown placement layer")]
    UnknownLayer,
    #[error("invalid rectangular footprint")]
    InvalidFootprint,
    #[error("placement outside grid")]
    Outside,
    #[error("placement cell is blocked")]
    Blocked,
    #[error("placement cell is occupied")]
    Occupied,
    #[error("object already placed")]
    AlreadyPlaced,
    #[error("object is not placed")]
    NotPlaced,
}

/// Bounded top-down rectangular grid. Right and bottom edges are exclusive.
/// Private fields keep the coordinate conversion valid after construction.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GridLayout {
    columns: i32,
    rows: i32,
    left: f32,
    top: f32,
    cell_width: f32,
    cell_height: f32,
}
impl GridLayout {
    pub fn new(columns: i32, rows: i32, left: f32, top: f32,
        cell_width: f32, cell_height: f32) -> Result<Self, PlacementError> {
        if !Self::valid_axis(columns, left, cell_width) || !Self::valid_axis(rows, top, cell_height) {
            return Err(PlacementError::InvalidGrid);
        }
        Ok(Self { columns, rows, left, top, cell_width, cell_height })
    }
    // Calculate boundaries with wider intermediates, then use the same rounded
    // boundaries for validation, hit testing and center conversion.
    fn edge(origin: f32, step: f32, index: i32) -> f32 {
        (f64::from(origin) + f64::from(step) * f64::from(index)) as f32
    }
    fn midpoint(a: f32, b: f32) -> f32 { ((f64::from(a) + f64::from(b)) * 0.5) as f32 }
    fn valid_axis(count: i32, origin: f32, step: f32) -> bool {
        if !(1..=MAX_GRID_AXIS).contains(&count) || !origin.is_finite() || !step.is_finite() || step <= 0. {
            return false;
        }
        // Reject degenerate coordinates (e.g. a tiny cell at a huge origin)
        // rather than return centers that round onto an adjacent cell.
        let mut previous = origin;
        for index in 1..=count {
            let next = Self::edge(origin, step, index);
            let middle = Self::midpoint(previous, next);
            if !next.is_finite() || !(previous < middle && middle < next) { return false; }
            previous = next;
        }
        true
    }
    /// Revalidate geometry that came from serialized authoring data.
    pub fn validate(&self) -> Result<(), PlacementError> {
        Self::new(self.columns, self.rows, self.left, self.top, self.cell_width, self.cell_height).map(|_| ())
    }
    pub fn left(&self) -> f32 { self.left }
    pub fn top(&self) -> f32 { self.top }
    pub fn cell_width(&self) -> f32 { self.cell_width }
    pub fn cell_height(&self) -> f32 { self.cell_height }
    pub fn columns(&self) -> i32 { self.columns }
    pub fn rows(&self) -> i32 { self.rows }
    pub fn right(&self) -> f32 { Self::edge(self.left, self.cell_width, self.columns) }
    pub fn bottom(&self) -> f32 { Self::edge(self.top, self.cell_height, self.rows) }
    pub fn contains(&self, cell: GridPosition) -> bool {
        (0..self.columns).contains(&cell.column) && (0..self.rows).contains(&cell.row)
    }
    fn axis_cell(point: f32, origin: f32, step: f32, count: i32) -> Option<i32> {
        if !point.is_finite() || point < origin || point >= Self::edge(origin, step, count) { return None; }
        // Find the last boundary <= point. This also handles fractional steps.
        let (mut lo, mut hi) = (0, count);
        while hi-lo > 1 {
            let mid = lo + (hi-lo)/2;
            if point < Self::edge(origin, step, mid) { hi = mid; } else { lo = mid; }
        }
        Some(lo)
    }
    pub fn cell_at(&self, x: f32, y: f32) -> Option<GridPosition> {
        Some(GridPosition { column: Self::axis_cell(x, self.left, self.cell_width, self.columns)?,
            row: Self::axis_cell(y, self.top, self.cell_height, self.rows)? })
    }
    pub fn center(&self, cell: GridPosition) -> Option<WorldPosition> {
        self.contains(cell).then(|| WorldPosition {
            x: Self::midpoint(Self::edge(self.left, self.cell_width, cell.column),
                Self::edge(self.left, self.cell_width, cell.column+1)),
            y: Self::midpoint(Self::edge(self.top, self.cell_height, cell.row),
                Self::edge(self.top, self.cell_height, cell.row+1)),
        })
    }
}

/// Rectangular area with a top-left anchor. Width and height are in cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Footprint { pub anchor: GridPosition, pub width: i32, pub height: i32 }
impl Footprint {
    pub fn single(anchor: GridPosition) -> Self { Self { anchor, width: 1, height: 1 } }
    fn checked_end(self, grid: &GridLayout) -> Result<(i32, i32), PlacementError> {
        if self.width <= 0 || self.height <= 0 || i64::from(self.width)*i64::from(self.height) > MAX_FOOTPRINT_CELLS {
            return Err(PlacementError::InvalidFootprint);
        }
        let right = self.anchor.column.checked_add(self.width).ok_or(PlacementError::Outside)?;
        let bottom = self.anchor.row.checked_add(self.height).ok_or(PlacementError::Outside)?;
        if !grid.contains(self.anchor) || right > grid.columns || bottom > grid.rows {
            return Err(PlacementError::Outside);
        }
        Ok((right, bottom))
    }
    fn cells(self, end: (i32, i32)) -> impl Iterator<Item = CellKey> {
        (self.anchor.row..end.1).flat_map(move |row| (self.anchor.column..end.0).map(move |column| (row, column)))
    }
    fn end(self) -> (i32, i32) { (self.anchor.column+self.width, self.anchor.row+self.height) }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Placement { pub object: ObjectId, pub layer: String, pub footprint: Footprint }

#[derive(Default, Debug)]
struct Layer { occupied: BTreeMap<CellKey, ObjectId>, blocked: BTreeSet<CellKey> }

/// Independent scope (scene, board, etc.). Sparse storage: empty cells cost no memory.
/// Each object can occupy one rectangular footprint on one named layer per grid.
#[derive(Debug)]
pub struct PlacementGrid {
    layout: GridLayout,
    layers: BTreeMap<String, Layer>,
    placements: BTreeMap<u64, Placement>,
}
impl PlacementGrid {
    pub fn new(layout: GridLayout) -> Self {
        Self { layout, layers: BTreeMap::new(), placements: BTreeMap::new() }
    }
    pub fn layout(&self) -> &GridLayout { &self.layout }
    pub fn layers(&self) -> impl Iterator<Item = &str> { self.layers.keys().map(String::as_str) }
    pub fn blocked_cells(&self, layer: &str) -> Result<impl Iterator<Item = GridPosition> + '_, PlacementError> {
        Ok(self.layer(layer)?.blocked.iter().map(|&(row, column)| GridPosition { row, column }))
    }
    pub fn add_layer(&mut self, name: &str) -> Result<(), PlacementError> {
        if name.trim().is_empty() || self.layers.contains_key(name) { return Err(PlacementError::InvalidLayer); }
        self.layers.insert(name.into(), Layer::default());
        Ok(())
    }
    fn layer(&self, name: &str) -> Result<&Layer, PlacementError> {
        self.layers.get(name).ok_or(PlacementError::UnknownLayer)
    }
    fn layer_mut(&mut self, name: &str) -> Result<&mut Layer, PlacementError> {
        self.layers.get_mut(name).ok_or(PlacementError::UnknownLayer)
    }
    /// Different layers do not conflict. Projects may impose extra rules above this API.
    pub fn occupant(&self, layer: &str, cell: GridPosition) -> Result<Option<ObjectId>, PlacementError> {
        if !self.layout.contains(cell) { return Err(PlacementError::Outside); }
        Ok(self.layer(layer)?.occupied.get(&key(cell)).copied())
    }
    pub fn placement(&self, object: ObjectId) -> Option<&Placement> { self.placements.get(&object.0) }
    pub fn iter(&self) -> impl Iterator<Item = &Placement> { self.placements.values() }
    pub fn is_blocked(&self, layer: &str, cell: GridPosition) -> Result<bool, PlacementError> {
        if !self.layout.contains(cell) { return Err(PlacementError::Outside); }
        Ok(self.layer(layer)?.blocked.contains(&key(cell)))
    }
    /// Cannot block an occupied cell. Unblocking does not affect other layers.
    pub fn set_blocked(&mut self, layer: &str, cell: GridPosition, blocked: bool) -> Result<(), PlacementError> {
        if !self.layout.contains(cell) { return Err(PlacementError::Outside); }
        let layer = self.layer_mut(layer)?;
        if blocked {
            if layer.occupied.contains_key(&key(cell)) { return Err(PlacementError::Occupied); }
            layer.blocked.insert(key(cell));
        } else { layer.blocked.remove(&key(cell)); }
        Ok(())
    }
    fn check(&self, layer: &str, footprint: Footprint, ignore: Option<ObjectId>) -> Result<(), PlacementError> {
        let layer = self.layer(layer)?;
        let end = footprint.checked_end(&self.layout)?;
        for cell in footprint.cells(end) {
            if layer.blocked.contains(&cell) { return Err(PlacementError::Blocked); }
            if layer.occupied.get(&cell).is_some_and(|id| Some(*id) != ignore) { return Err(PlacementError::Occupied); }
        }
        Ok(())
    }
    /// Read-only check used by previews; no object is created or reserved.
    pub fn can_place(&self, layer: &str, footprint: Footprint) -> Result<(), PlacementError> {
        self.check(layer, footprint, None)
    }
    pub fn place(&mut self, object: ObjectId, layer: &str, footprint: Footprint) -> Result<(), PlacementError> {
        if self.placements.contains_key(&object.0) { return Err(PlacementError::AlreadyPlaced); }
        self.can_place(layer, footprint)?;
        self.insert_validated(Placement { object, layer: layer.into(), footprint });
        Ok(())
    }
    // These helpers operate only on previously validated footprints and layers.
    fn insert_validated(&mut self, placement: Placement) {
        let layer = self.layers.get_mut(&placement.layer).expect("validated placement layer");
        for cell in placement.footprint.cells(placement.footprint.end()) {
            layer.occupied.insert(cell, placement.object);
        }
        self.placements.insert(placement.object.0, placement);
    }
    /// Removes all cells of the object, leaving block rules untouched.
    pub fn remove(&mut self, object: ObjectId) -> Option<Placement> {
        let placement = self.placements.remove(&object.0)?;
        let layer = self.layers.get_mut(&placement.layer).expect("registered placement layer");
        for cell in placement.footprint.cells(placement.footprint.end()) { layer.occupied.remove(&cell); }
        Some(placement)
    }
    /// Move or change layer/size atomically. A failed move preserves the old footprint.
    /// Logical relocation does not change the entity's ECS world transform.
    pub fn relocate(&mut self, object: ObjectId, layer: &str, footprint: Footprint) -> Result<(), PlacementError> {
        if !self.placements.contains_key(&object.0) { return Err(PlacementError::NotPlaced); }
        self.check(layer, footprint, Some(object))?;
        self.remove(object);
        self.insert_validated(Placement { object, layer: layer.into(), footprint });
        Ok(())
    }
    /// Scene supplies its liveness policy (despawned, dead, etc.). Stable ObjectId order.
    /// This API does not own entities or implicitly inspect their health.
    pub fn retain(&mut self, mut keep: impl FnMut(ObjectId) -> bool) -> Vec<ObjectId> {
        let removed: Vec<_> = self.placements.values().map(|p| p.object).filter(|id| !keep(*id)).collect();
        for &id in &removed { self.remove(id); }
        removed
    }
}

/// Store logical data only. Rebuild the redundant cell index with the public API.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlacementSnapshot {
    layout: GridLayout,
    layers: Vec<(String, Vec<CellKey>)>,
    placements: Vec<Placement>,
}
impl PlacementGrid {
    pub(crate) fn snapshot(&self) -> PlacementSnapshot {
        PlacementSnapshot {
            layout: self.layout,
            layers: self.layers.iter().map(|(name, layer)| (name.clone(), layer.blocked.iter().copied().collect())).collect(),
            placements: self.placements.values().cloned().collect(),
        }
    }
    pub(crate) fn from_snapshot(snapshot: PlacementSnapshot) -> Result<Self, PlacementError> {
        let g = snapshot.layout;
        let mut grid = Self::new(GridLayout::new(g.columns, g.rows, g.left, g.top, g.cell_width, g.cell_height)?);
        for (layer, cells) in snapshot.layers {
            grid.add_layer(&layer)?;
            for (row, column) in cells { grid.set_blocked(&layer, GridPosition { row, column }, true)?; }
        }
        for p in snapshot.placements { grid.place(p.object, &p.layer, p.footprint)?; }
        Ok(grid)
    }
}

/// Optional authored grid. Scene restart recreates this layout and its layers,
/// not the runtime placements. All positions remain logical, not transforms.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GridDefinition {
    pub layout: GridLayout,
    #[serde(default)] pub layers: Vec<String>,
}
impl GridDefinition {
    pub fn build(&self) -> Result<PlacementGrid, PlacementError> {
        self.layout.validate()?;
        let mut grid = PlacementGrid::new(self.layout);
        for layer in &self.layers { grid.add_layer(layer)?; }
        Ok(grid)
    }
}

/// Commands shared by Rust and Lua. Configuration commands have no object target.
#[derive(Clone, Debug)]
pub enum PlacementCommand {
    Configure(GridLayout),
    AddLayer(String),
    Block { layer: String, cell: GridPosition, blocked: bool },
    Place { object: ObjectId, layer: String, footprint: Footprint },
    Relocate { object: ObjectId, layer: String, footprint: Footprint },
    Shift { object: ObjectId, dc: i32, dr: i32 },
    Remove { object: ObjectId },
}
impl PlacementCommand {
    pub fn target_object(&self) -> Option<ObjectId> {
        match self {
            Self::Place { object, .. } | Self::Relocate { object, .. } | Self::Shift { object, .. } | Self::Remove { object } => Some(*object),
            _ => None,
        }
    }
}

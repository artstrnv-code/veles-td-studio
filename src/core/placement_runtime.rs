//! Game-owned logical placement. No ECS handles or project-specific rules.
use super::*;
use crate::placement::{GridLayout, PlacementGrid, Footprint, PlacementCommand, PlacementError};

fn error(e: PlacementError) -> GameError { GameError::InvalidCommand(e.to_string()) }
impl Game {
    /// Immutable view; mutation must pass through Game to validate public IDs.
    pub fn placement_grid(&self) -> Option<&PlacementGrid> { self.placement.as_ref() }
    fn grid_mut(&mut self) -> Result<&mut PlacementGrid, GameError> {
        self.placement.as_mut().ok_or_else(|| GameError::InvalidCommand("no placement grid".into()))
    }
    /// One optional grid per world. Do not silently replace an existing grid.
    pub fn configure_placement(&mut self, layout: GridLayout) -> Result<(), GameError> {
        layout.validate().map_err(error)?;
        self.install_placement(PlacementGrid::new(layout))
    }
    /// Used by scene/board checkpoint migration as well as configuration.
    pub(crate) fn install_placement(&mut self, grid: PlacementGrid) -> Result<(), GameError> {
        if self.placement.is_some() { return Err(GameError::InvalidCommand("placement grid already configured".into())); }
        grid.layout().validate().map_err(error)?;
        for p in grid.iter() { self.require_placeable(p.object)?; }
        self.placement = Some(grid);
        Ok(())
    }
    fn require_placeable(&self, id: ObjectId) -> Result<(), GameError> {
        self.entity_of(id)?;
        if self.lifecycle_state(id) == LifecycleState::Dead {
            return Err(GameError::InvalidCommand("cannot place a dead object".into()));
        }
        Ok(())
    }
    pub fn add_placement_layer(&mut self, layer: &str) -> Result<(), GameError> {
        self.grid_mut()?.add_layer(layer).map_err(error)
    }
    pub fn set_placement_blocked(&mut self, layer: &str, cell: GridPosition, blocked: bool) -> Result<(), GameError> {
        self.grid_mut()?.set_blocked(layer, cell, blocked).map_err(error)
    }
    pub fn place_object(&mut self, object: ObjectId, layer: &str, footprint: Footprint) -> Result<(), GameError> {
        self.require_placeable(object)?;
        self.grid_mut()?.place(object, layer, footprint).map_err(error)
    }
    pub fn relocate_object(&mut self, object: ObjectId, layer: &str, footprint: Footprint) -> Result<(), GameError> {
        self.require_placeable(object)?;
        self.grid_mut()?.relocate(object, layer, footprint).map_err(error)
    }
    /// Does not despawn or move the object. Idempotent for a present object.
    pub fn unplace_object(&mut self, object: ObjectId) -> Result<bool, GameError> {
        self.entity_of(object)?;
        Ok(self.grid_mut()?.remove(object).is_some())
    }
    /// Attempt a relative grid shift, preserving identity, health and script state.
    /// Contested, blocked or off-board destinations are ordinary gameplay misses.
    pub fn shift_placed_object(&mut self, object: ObjectId, dc: i32, dr: i32) -> Result<bool, GameError> {
        let entity = self.entity_of(object)?;
        if self.lifecycle_state(object) != LifecycleState::Active || self.parent(object).is_some() { return Ok(false); }
        let Some(grid) = self.placement_grid() else { return Ok(false); };
        let Some(p) = grid.iter().find(|p| p.object == object).cloned() else { return Ok(false); };
        let layout = *grid.layout();
        let Some(column) = p.footprint.anchor.column.checked_add(dc) else { return Ok(false); };
        let Some(row) = p.footprint.anchor.row.checked_add(dr) else { return Ok(false); };
        let anchor = GridPosition { column, row };
        let Some(center) = layout.center(anchor) else { return Ok(false); };
        let Some(old_center) = layout.center(p.footprint.anchor) else { return Ok(false); };
        let footprint = Footprint { anchor, ..p.footprint };
        let mut local = *self.world.get::<LocalTransform>(entity).expect("local transform");
        local.x += center.x - old_center.x; local.y += center.y - old_center.y;
        if !local.x.is_finite() || !local.y.is_finite() { return Ok(false); }
        if self.grid_mut()?.relocate(object, &p.layer, footprint).is_err() { return Ok(false); }
        self.set_transform(object, local)?;
        if self.combat_lane(object).is_some() { self.set_combat_lane(object, Some(row))?; }
        Ok(true)
    }
    pub fn apply_placement_command(&mut self, command: PlacementCommand) -> Result<(), GameError> {
        match command {
            PlacementCommand::Configure(layout) => self.configure_placement(layout),
            PlacementCommand::AddLayer(layer) => self.add_placement_layer(&layer),
            PlacementCommand::Block { layer, cell, blocked } => self.set_placement_blocked(&layer, cell, blocked),
            PlacementCommand::Place { object, layer, footprint } => self.place_object(object, &layer, footprint),
            PlacementCommand::Relocate { object, layer, footprint } => self.relocate_object(object, &layer, footprint),
            PlacementCommand::Shift { object, dc, dr } => self.shift_placed_object(object, dc, dr).map(|_| ()),
            PlacementCommand::Remove { object } => self.unplace_object(object).map(|_| ()),
        }
    }
}

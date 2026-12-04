//! Generic pointer action routed through existing interaction events.
//! The clicked object acts as its own source because a host pointer is not an ECS actor.
use crate::{Game, GameError, LifecycleState, interactions::InteractionOutcome, scenes::SceneStatus, scripting::LuaRuntime};

/// Dispatch the nearest active, enabled click target within the given world radius.
/// Equal distances prefer the highest public ID (newer object). Returns true only
/// when a target was accepted. No game-specific reward logic belongs in the host.
pub fn click_at(game: &mut Game, lua: &LuaRuntime, x: f32, y: f32, radius: f32) -> Result<bool, GameError> {
    click_at_with_radius(game, lua, x, y, radius, |_| None)
}

/// Per-definition pointer radius, independent of collision geometry. The fallback
/// keeps old hosts and authored projects compatible. Closest eligible target wins.
pub fn click_at_with_radius(game: &mut Game, lua: &LuaRuntime, x: f32, y: f32, radius: f32,
    mut custom_radius: impl FnMut(&str) -> Option<f32>) -> Result<bool, GameError> {
    if !x.is_finite() || !y.is_finite() || !radius.is_finite() || radius < 0. {
        return Err(GameError::InvalidCommand("invalid pointer coordinates".into()));
    }
    if game.scene().status() != SceneStatus::Running { return Ok(false); }
    let mut best: Option<(crate::api::ObjectId, f64)> = None;
    for object in game.object_snapshots() {
        if object.lifecycle != LifecycleState::Active || !game.interaction_spec(object.id, "click").is_some_and(|s| s.enabled) { continue; }
        let Some(p) = object.position else { continue; };
        let distance = (f64::from(p.x)-f64::from(x)).hypot(f64::from(p.y)-f64::from(y));
        let hit_radius = object.definition.as_deref().and_then(&mut custom_radius).unwrap_or(radius);
        if !hit_radius.is_finite() || hit_radius < 0. { return Err(GameError::InvalidCommand("invalid target hit radius".into())); }
        if distance <= f64::from(hit_radius) && best.is_none_or(|(id, d)| distance < d || (distance == d && object.id.0 > id.0)) { best = Some((object.id, distance)); }
    }
    let Some((id, _)) = best else { return Ok(false); };
    if game.request_interaction(id, id, "click")? != InteractionOutcome::Accepted { return Ok(false); }
    // Dispatch without advancing simulation or calling on_update.
    game.dispatch_script_events(lua)?;
    Ok(true)
}

/// The project chooses how the second pointer click is interpreted. Grid is the
/// backwards-compatible default; world targets may also lie outside planting cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerTargetMode { Grid, World }
#[derive(Clone, Copy, Debug)]
pub struct PointerTarget { pub position: crate::WorldPosition, pub cell: Option<crate::GridPosition> }
/// Shared by preview feedback, input dispatch, and headless clients.
pub fn resolve_pointer_target(grid: &crate::placement::GridLayout, mode: PointerTargetMode,
    bounds: super::FieldBounds, x: f32, y: f32) -> Option<PointerTarget> {
    if !bounds.contains(x,y) { return None; }
    let cell = grid.cell_at(x,y);
    let position = match mode {
        PointerTargetMode::Grid => grid.center(cell?)?,
        PointerTargetMode::World => crate::WorldPosition { x, y },
    };
    Some(PointerTarget { position, cell })
}
pub fn active_pointer_target(game: &Game, bounds: super::FieldBounds, x:f32, y:f32) -> Option<PointerTarget> {
    let id = crate::api::ObjectId(game.script_value(None,"pointer_aim")?.as_u64()?);
    if game.lifecycle_state(id) != LifecycleState::Active || !game.interaction_spec(id,"aim_target").is_some_and(|s|s.enabled) { return None; }
    let mode = if game.script_value(Some(id),"pointer_target_mode").and_then(|v|v.as_str()) == Some("world") { PointerTargetMode::World } else { PointerTargetMode::Grid };
    resolve_pointer_target(game.placement_grid()?.layout(), mode, bounds, x, y)
}
/// A two-step, project-authored pointer action. The host transports the resolved
/// position; Lua owns the charge, attack and cancellation. Headless callers use
/// the planting bounds by default or supply an explicit play area below.
pub fn aim_at(game: &mut Game, lua: &LuaRuntime, x: f32, y: f32, radius: f32,
    custom_radius: impl FnMut(&str) -> Option<f32>) -> Result<bool, GameError> {
    let bounds = game.placement_grid().map(|g| super::FieldBounds::from_grid(g.layout())).unwrap_or_default();
    aim_at_with_bounds(game, lua, bounds, x, y, radius, custom_radius)
}
/// A graphical host supplies its visible play area; this permits targeting the
/// visible sidewalks as well as the lawn, without changing placement rules.
pub fn aim_at_with_bounds(game: &mut Game, lua: &LuaRuntime, bounds: super::FieldBounds,
    x: f32, y: f32, radius: f32, mut custom_radius: impl FnMut(&str) -> Option<f32>) -> Result<bool, GameError> {
    use crate::api::ObjectId;
    if game.scene().status() != SceneStatus::Running || !x.is_finite() || !y.is_finite() || !radius.is_finite() || radius < 0. { return Ok(false); }
    if let Some(id) = game.script_value(None, "pointer_aim").and_then(|v| v.as_u64()).map(ObjectId) {
        if game.lifecycle_state(id) != LifecycleState::Active || !game.interaction_spec(id, "aim_target").is_some_and(|s| s.enabled) {
            game.remove_script_value(None, "pointer_aim")?;
            return Ok(false);
        }
        let Some(target) = active_pointer_target(game,bounds,x,y) else { return Ok(true); };
        let pos = target.position;
        game.set_script_value(Some(id), "pointer_target", serde_json::json!({"x":pos.x,"y":pos.y,"row":target.cell.map(|c|c.row),"column":target.cell.map(|c|c.column)}))?;
        if game.request_interaction(id, id, "aim_target")? == InteractionOutcome::Accepted { game.dispatch_script_events(lua)?; }
        return Ok(true);
    }
    let mut best: Option<(ObjectId, f64)> = None;
    for o in game.object_snapshots() {
        if o.lifecycle != LifecycleState::Active || !game.interaction_spec(o.id,"aim").is_some_and(|s| s.enabled) { continue; }
        let Some(p) = o.position else { continue; };
        let r = o.definition.as_deref().and_then(&mut custom_radius).unwrap_or(radius);
        let d = f64::from(p.x-x).hypot(f64::from(p.y-y));
        if r.is_finite() && r>=0. && d<=f64::from(r) && best.is_none_or(|(id,old)| d<old || (d==old && o.id.0>id.0)) { best=Some((o.id,d)); }
    }
    if let Some((id,_)) = best {
        if game.request_interaction(id,id,"aim")? == InteractionOutcome::Accepted { game.dispatch_script_events(lua)?; return Ok(true); }
    }
    Ok(false)
}

//! Headless placement tests: no renderer, game definitions or assets required.
use pvz2_engine::{GridPosition, api::ObjectId,
    placement::{Footprint, GridLayout, PlacementError as E, PlacementGrid, MAX_GRID_AXIS}};

fn cell(column: i32, row: i32) -> GridPosition { GridPosition { column, row } }
fn single(column: i32, row: i32) -> Footprint { Footprint::single(cell(column, row)) }
fn rect(column: i32, row: i32, width: i32, height: i32) -> Footprint {
    Footprint { anchor: cell(column, row), width, height }
}
fn grid() -> PlacementGrid {
    let mut grid = PlacementGrid::new(GridLayout::new(6, 5, -10., 5., 0.3, 2.5).unwrap());
    grid.add_layer("ground").unwrap();
    grid.add_layer("overlay").unwrap();
    grid
}

#[test]
fn fractional_geometry_round_trip_and_exclusive_edges() {
    let layout = GridLayout::new(6, 5, -10., 5., 0.3, 2.5).unwrap();
    assert_eq!(layout.cell_at(-10., 5.), Some(cell(0, 0)));
    assert_eq!(layout.cell_at(-9.7, 7.5), Some(cell(1, 1)));
    assert!(layout.cell_at(layout.right(), 5.).is_none());
    assert!(layout.cell_at(-10., layout.bottom()).is_none());
    assert!(layout.cell_at(-10.1, 5.).is_none());
    assert!(layout.cell_at(f32::NAN, 5.).is_none());
    assert!(layout.cell_at(-10., f32::INFINITY).is_none());
    assert!(layout.center(cell(-1, 0)).is_none());
    for row in 0..layout.rows() { for col in 0..layout.columns() {
        let c = cell(col, row);
        let p = layout.center(c).unwrap();
        assert_eq!(layout.cell_at(p.x, p.y), Some(c));
    }}
}

#[test]
fn invalid_geometry_is_rejected_before_any_allocation() {
    for (cols, rows, left, top, w, h) in [
        (0, 5, 0., 0., 1., 1.), (-1, 5, 0., 0., 1., 1.),
        (MAX_GRID_AXIS+1, 5, 0., 0., 1., 1.), (2, 2, 0., 0., 0., 1.),
        (2, 2, 0., 0., 1., -1.), (2, 2, f32::NAN, 0., 1., 1.),
        (2, 2, f32::MAX, 0., f32::MAX, 1.), (2, 2, 1e20, 0., 1., 1.),
    ] {
        assert_eq!(GridLayout::new(cols, rows, left, top, w, h).unwrap_err(), E::InvalidGrid);
    }
}

#[test]
fn multi_cell_placement_and_conflict_are_atomic() {
    let mut g = grid();
    let a = ObjectId(10);
    let b = ObjectId(20);
    let shape = rect(1, 1, 2, 2);
    g.place(a, "ground", shape).unwrap();
    for row in 1..3 { for col in 1..3 {
        assert_eq!(g.occupant("ground", cell(col, row)).unwrap(), Some(a));
    }}
    assert_eq!(g.placement(a).unwrap().footprint, shape);
    assert_eq!(g.place(b, "ground", rect(0, 0, 2, 2)), Err(E::Occupied));
    assert_eq!(g.occupant("ground", cell(0, 0)).unwrap(), None);
    assert!(g.placement(b).is_none());
    assert_eq!(g.place(a, "overlay", single(4, 4)), Err(E::AlreadyPlaced));
    assert_eq!(g.occupant("overlay", cell(4, 4)).unwrap(), None);
}

#[test]
fn layers_and_scopes_are_independent() {
    let mut g = grid();
    let mut other = grid();
    let a = ObjectId(1);
    let b = ObjectId(2);
    g.place(a, "ground", single(0, 0)).unwrap();
    g.place(b, "overlay", single(0, 0)).unwrap();
    other.place(a, "ground", single(5, 4)).unwrap();
    assert_eq!(g.occupant("ground", cell(0, 0)).unwrap(), Some(a));
    assert_eq!(g.occupant("overlay", cell(0, 0)).unwrap(), Some(b));
    assert_eq!(other.occupant("ground", cell(0, 0)).unwrap(), None);
    g.remove(a).unwrap();
    assert_eq!(g.occupant("overlay", cell(0, 0)).unwrap(), Some(b));
    assert_eq!(other.occupant("ground", cell(5, 4)).unwrap(), Some(a));
}

#[test]
fn blocked_cells_are_layer_local_and_cannot_cover_existing_placement() {
    let mut g = grid();
    let id = ObjectId(1);
    g.set_blocked("ground", cell(2, 2), true).unwrap();
    assert_eq!(g.can_place("ground", rect(1, 1, 2, 2)), Err(E::Blocked));
    assert_eq!(g.place(id, "ground", rect(1, 1, 2, 2)), Err(E::Blocked));
    assert_eq!(g.occupant("ground", cell(1, 1)).unwrap(), None);
    assert!(!g.is_blocked("overlay", cell(2, 2)).unwrap());
    g.place(id, "overlay", single(2, 2)).unwrap();
    assert_eq!(g.set_blocked("overlay", cell(2, 2), true), Err(E::Occupied));
    assert!(!g.is_blocked("overlay", cell(2, 2)).unwrap());
    g.set_blocked("ground", cell(2, 2), false).unwrap();
    g.place(ObjectId(2), "ground", rect(1, 1, 2, 2)).unwrap();
}

#[test]
fn relocation_preserves_old_footprint_on_any_rejection() {
    let mut g = grid();
    let a = ObjectId(1);
    let b = ObjectId(2);
    let start = rect(0, 0, 2, 2);
    g.place(a, "ground", start).unwrap();
    g.place(b, "ground", single(3, 0)).unwrap();
    g.set_blocked("overlay", cell(1, 0), true).unwrap();
    assert_eq!(g.relocate(a, "ground", rect(2, 0, 2, 2)), Err(E::Occupied));
    assert_eq!(g.relocate(a, "ground", rect(5, 4, 2, 2)), Err(E::Outside));
    assert_eq!(g.relocate(a, "overlay", start), Err(E::Blocked));
    assert_eq!(g.relocate(a, "missing", start), Err(E::UnknownLayer));
    assert_eq!(g.placement(a).unwrap().footprint, start);
    assert_eq!(g.occupant("ground", cell(0, 0)).unwrap(), Some(a));
    assert_eq!(g.occupant("ground", cell(2, 0)).unwrap(), None);
    // Overlap with the object's own old cells is allowed.
    g.relocate(a, "ground", rect(1, 0, 2, 2)).unwrap();
    assert_eq!(g.occupant("ground", cell(0, 0)).unwrap(), None);
    assert_eq!(g.occupant("ground", cell(2, 1)).unwrap(), Some(a));
    // Relocation can also resize and switch layers.
    g.relocate(a, "overlay", single(4, 4)).unwrap();
    assert_eq!(g.occupant("ground", cell(2, 1)).unwrap(), None);
    assert_eq!(g.occupant("ground", cell(3, 0)).unwrap(), Some(b));
    assert_eq!(g.occupant("overlay", cell(4, 4)).unwrap(), Some(a));
}

#[test]
fn removal_and_lifecycle_cleanup_release_every_cell_in_stable_order() {
    let mut g = grid();
    g.place(ObjectId(9), "ground", rect(0, 0, 2, 2)).unwrap();
    g.place(ObjectId(3), "ground", rect(2, 0, 2, 2)).unwrap();
    g.place(ObjectId(4), "overlay", single(2, 0)).unwrap();
    assert_eq!(g.iter().map(|p| p.object.0).collect::<Vec<_>>(), vec![3, 4, 9]);
    assert_eq!(g.retain(|id| id == ObjectId(4)), vec![ObjectId(3), ObjectId(9)]);
    for row in 0..2 { for col in 0..4 {
        assert_eq!(g.occupant("ground", cell(col, row)).unwrap(), None);
    }}
    assert_eq!(g.occupant("overlay", cell(2, 0)).unwrap(), Some(ObjectId(4)));
    assert!(g.remove(ObjectId(3)).is_none());
    g.remove(ObjectId(4)).unwrap();
    assert_eq!(g.iter().count(), 0);
}

#[test]
fn malformed_requests_leave_no_partial_state() {
    let mut g = grid();
    assert_eq!(g.add_layer(""), Err(E::InvalidLayer));
    assert_eq!(g.add_layer("ground"), Err(E::InvalidLayer));
    let id = ObjectId(1);
    for (shape, expected) in [
        (rect(0, 0, 0, 1), E::InvalidFootprint), (rect(0, 0, 1, -1), E::InvalidFootprint),
        (rect(0, 0, i32::MAX, i32::MAX), E::InvalidFootprint),
        (single(i32::MAX, 0), E::Outside), (single(-1, 0), E::Outside),
        (rect(5, 4, 2, 1), E::Outside),
    ] { assert_eq!(g.place(id, "ground", shape), Err(expected)); }
    assert_eq!(g.place(id, "missing", single(0, 0)), Err(E::UnknownLayer));
    assert_eq!(g.relocate(id, "ground", single(0, 0)), Err(E::NotPlaced));
    assert_eq!(g.occupant("ground", cell(6, 0)), Err(E::Outside));
    assert_eq!(g.iter().count(), 0);
    g.place(id, "ground", single(5, 4)).unwrap();
}

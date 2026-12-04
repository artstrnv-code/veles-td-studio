//! Headless regressions for camera authoring, precision targeting and generic lists.
use pvz2_engine::{creator::{CameraView, FieldBounds, SceneDocument, scene_edit::SceneDraft,
    input::{PointerTargetMode, resolve_pointer_target, aim_at_with_bounds, active_pointer_target}},
    placement::GridLayout, project::ProjectRuntime, GridPosition, WorldPosition, ui_list::ScrollList};
use std::path::Path;

fn near(actual:f32,expected:f32) { assert!((actual-expected).abs()<0.001,"{actual} != {expected}"); }

#[test]
fn pointer_modes_share_bounds_but_do_not_share_snapping() {
    let grid=GridLayout::new(9,5,0.,0.,64.,64.).unwrap();
    let bounds=FieldBounds{left:-100.,top:-30.,width:780.,height:380.};
    let (x,y)=(410.25,142.75);
    let cell=resolve_pointer_target(&grid,PointerTargetMode::Grid,bounds,x,y).unwrap();
    assert_eq!(cell.cell,Some(GridPosition{column:6,row:2}));near(cell.position.x,416.);near(cell.position.y,160.);
    let point=resolve_pointer_target(&grid,PointerTargetMode::World,bounds,x,y).unwrap();
    assert_eq!(point.cell,cell.cell);near(point.position.x,x);near(point.position.y,y);
    // The sidewalk lies inside the camera's play area but outside the planting grid.
    assert!(resolve_pointer_target(&grid,PointerTargetMode::Grid,bounds,601.5,170.).is_none());
    let sidewalk=resolve_pointer_target(&grid,PointerTargetMode::World,bounds,601.5,170.).unwrap();
    assert_eq!(sidewalk.cell,None);near(sidewalk.position.x,601.5);
    assert!(resolve_pointer_target(&grid,PointerTargetMode::World,bounds,bounds.right(),170.).is_none());
    assert!(resolve_pointer_target(&grid,PointerTargetMode::World,bounds,f32::NAN,170.).is_none());
}

#[cfg(feature = "pvz-playtest-tests")]
#[test]
fn camera_crop_preserves_authored_grid_and_round_trips() {
    let root=Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/projects/pvz_playtest"));
    for i in 1..=30 {
        let text=std::fs::read_to_string(root.join(format!("scenes/level_{i:02}.toml"))).unwrap();
        let doc=SceneDocument::parse(&text).unwrap();
        let grid=&doc.source.placement.as_ref().unwrap().layout;
        let full=doc.background_bounds.unwrap().union(FieldBounds::from_grid(grid));
        let frame=doc.camera.frame(full);near(doc.camera.zoom,1.2);near(frame.width,full.width/1.2);
        assert!(frame.left<grid.left() && frame.right()>grid.right());
        assert!(frame.top<grid.top() && frame.bottom()>grid.bottom());
        let draft=SceneDraft::parse(&text).unwrap();
        let roundtrip=SceneDocument::parse(&draft.to_toml().unwrap()).unwrap();
        assert_eq!(roundtrip.camera,doc.camera);
        assert_eq!(roundtrip.source.placement.as_ref().unwrap().layout,*grid);
    }
    assert!(CameraView{zoom:0.,offset:[0.,0.]}.validate().is_err());
    assert!(CameraView{zoom:1.,offset:[f32::NAN,0.]}.validate().is_err());
    assert_eq!(SceneDocument::parse("id='legacy'\n").unwrap().camera,CameraView::default());
}

#[cfg(feature = "pvz-playtest-tests")]
#[test]
fn banana_fires_at_the_exact_off_grid_pointer() {
    let root=Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/projects/pvz_playtest"));
    let mut r=ProjectRuntime::load_with_scene(root,Some(Path::new("scenes/level_17.toml")),false).unwrap();
    let bounds=r.scene_document.as_ref().unwrap().background_bounds.unwrap();
    let launch=WorldPosition{x:96.,y:96.};
    let id=r.game.spawn("banana",launch).unwrap();r.game.dispatch_script_events(&r.lua).unwrap();
    assert!(aim_at_with_bounds(&mut r.game,&r.lua,bounds,launch.x,launch.y,20.,|_|None).unwrap());
    assert_eq!(r.game.script_value(None,"pointer_aim").and_then(|v|v.as_u64()),Some(id.0));
    // Clicking outside the play area must not spend the shot or cancel the reticle.
    assert!(aim_at_with_bounds(&mut r.game,&r.lua,bounds,bounds.right()+5.,146.,20.,|_|None).unwrap());
    assert_eq!(r.game.script_value(None,"pointer_aim").and_then(|v|v.as_u64()),Some(id.0));
    let (x,y)=(611.25,147.75);
    let t=active_pointer_target(&r.game,bounds,x,y).unwrap();assert_eq!(t.cell,None);near(t.position.x,x);near(t.position.y,y);
    assert!(aim_at_with_bounds(&mut r.game,&r.lua,bounds,x,y,20.,|_|None).unwrap());
    assert!(r.game.script_value(None,"pointer_aim").is_none());
    let target=r.game.script_value(Some(id),"pointer_target").unwrap();
    near(target["x"].as_f64().unwrap() as f32,x);near(target["y"].as_f64().unwrap() as f32,y);
    assert!(target["row"].is_null() && target["column"].is_null());
    for _ in 0..30 {r.step().unwrap();}
    let rockets:Vec<_>=r.game.object_snapshots().into_iter().filter(|o|o.definition.as_deref()==Some("banana_rocket")).collect();
    assert_eq!(rockets.len(),1);near(rockets[0].position.unwrap().x,x);
}

#[test]
fn short_lists_center_without_becoming_scrollable() {
    assert_eq!(ScrollList::content_extent(3,200.,12.),624.);
    assert_eq!(ScrollList::centered_padding(3,200.,12.,800.),88.);
    assert_eq!(ScrollList::max_offset(3,200.,12.,800.),0.);
    assert_eq!(ScrollList::centered_padding(3,200.,12.,500.),0.);
    assert_eq!(ScrollList::max_offset(3,200.,12.,500.),124.);
}

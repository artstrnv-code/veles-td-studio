//! Field calibration is pure geometry and scene TOML, without a GUI dependency.
use pvz2_engine::creator::{FieldBounds, SceneDocument, scene_edit::SceneDraft};
const LEVEL: &str = include_str!("../projects/pvz_playtest/scenes/level_01.toml");
fn near(a:f32,b:f32) { assert!((a-b).abs()<0.001,"{a} != {b}"); }
#[test]
fn reverse_selection_clamps_and_maps_to_world() {
    let bounds=FieldBounds{left:-100.,top:-50.,width:800.,height:400.};
    let b=bounds.selection([0.75,1.2],[0.25,0.25]).unwrap();
    assert_eq!(b,FieldBounds{left:100.,top:50.,width:400.,height:300.});
    assert!(bounds.selection([0.5,0.5],[0.5,0.9]).is_err());
    assert!(bounds.selection([f32::NAN,0.],[1.,1.]).is_err());
}
#[test]
fn align_image_keeps_original_grid() {
    let grid=FieldBounds{left:0.,top:0.,width:576.,height:320.};
    let fitted=grid.align_image([0.25,0.2],[0.85,0.8]).unwrap();
    let lawn=fitted.selection([0.25,0.2],[0.85,0.8]).unwrap();
    near(lawn.left,grid.left);near(lawn.top,grid.top);near(lawn.width,grid.width);near(lawn.height,grid.height);
    let view=grid.union(fitted);
    near(view.left,fitted.left);near(view.top,fitted.top);near(view.width,fitted.width);near(view.height,fitted.height);
}
#[test]
fn independent_bounds_roundtrip_keeps_gameplay_and_legacy_defaults() {
    let legacy=SceneDocument::parse(LEVEL).unwrap();
    assert!(legacy.background_bounds.is_none());assert!(legacy.show_grid);
    let mut draft=SceneDraft::parse(LEVEL).unwrap();
    let bounds=FieldBounds{left:-180.,top:-80.,width:850.,height:480.};
    draft.document.background_bounds=Some(bounds);draft.document.show_grid=false;
    let text=draft.to_toml().unwrap();let parsed=SceneDocument::parse(&text).unwrap();
    assert_eq!(parsed.background_bounds,Some(bounds));assert!(!parsed.show_grid);
    let a:toml::Table=toml::from_str(LEVEL).unwrap();let b:toml::Table=toml::from_str(&text).unwrap();
    for key in ["placement","objects","waves","rules"] { assert_eq!(a.get(key),b.get(key),"{key}"); }
}
#[test]
fn invalid_background_rect_is_rejected() {
    let mut draft=SceneDraft::parse(LEVEL).unwrap();
    draft.document.background_bounds=Some(FieldBounds{left:0.,top:0.,width:0.,height:10.});
    assert!(draft.to_toml().is_err());
    let text="id = 'invalid'\n[visual.background_bounds]\nleft = 0.0\ntop = 0.0\nwidth = -1.0\nheight = 10.0\n";
    assert!(SceneDocument::parse(text).is_err());
}

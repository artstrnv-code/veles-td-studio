//! Headless tests for reusable canvas geometry, data-driven campaign maps and
//! the Ankylosaurus displacement. Run with the normal Rust test harness.
use pvz2_engine::{campaign::Campaign, ui_canvas::{CanvasItem, CanvasView, ScrollCanvas, hit_test}, project::ProjectRuntime, WorldPosition};
use std::path::Path;

fn near(a: f32, b: f32) { assert!((a-b).abs()<0.01,"{a} != {b}"); }
fn root()-> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/projects/pvz_playtest")) }

#[test]
fn canvas_transform_bounds_and_hit_testing() {
    let view=CanvasView::new([2000.,1000.],[800.,600.],1.);
    let mut state=ScrollCanvas::default();
    state.drag(&view,[-9999.,-9999.]);
    assert_eq!(state.offset,[1200.,400.]);
    state.drag(&view,[100.,50.]);
    assert_eq!(state.offset,[1100.,350.]);
    let point=[1320.25,540.75];
    let local=view.to_view(point,state.offset);
    let roundtrip=view.to_content(local,state.offset);
    near(roundtrip[0],point[0]);near(roundtrip[1],point[1]);
    let item=CanvasItem{center:point,size:[100.,80.]};
    assert_eq!(hit_test(&[item],roundtrip),Some(0));
    assert_eq!(hit_test(&[item],[point[0]+51.,point[1]]),None);
    // Select the topmost overlapping item.
    assert_eq!(hit_test(&[item,item],point),Some(1));
    state.reveal(&view,CanvasItem{center:[300.,200.],size:[20.,20.]});
    assert_eq!(state.target,[0.,0.]);
    assert!(state.advance(&view,0.016));
    assert!(state.offset[0]<1100. && state.offset[0]>0.);
    for _ in 0..100 {state.advance(&view,0.016);}
    assert_eq!(state.offset,[0.,0.]);
    let fit=CanvasView::fit_height([500.,500.],[800.,400.]);
    near(fit.scale,0.8);assert_eq!(fit.max_offset(),[0.,0.]);
    near(fit.padding()[0],200.);
}

#[cfg(feature = "pvz-playtest-tests")]
#[test]
fn campaign_maps_cover_all_existing_levels() {
    let campaign=Campaign::load(root()).unwrap();
    assert_eq!(campaign.worlds.len(),3);
    assert_eq!(campaign.worlds.iter().map(|w|w.levels.len()).sum::<usize>(),30);
    for world in &campaign.worlds {
        let map=world.map.as_ref().unwrap();
        assert!(!map.decorations.is_empty());
        assert!(world.levels.iter().all(|l|l.map_position.is_some()));
    }
    let mut invalid=campaign.clone();invalid.worlds[0].levels[0].map_position=Some([-1.,80.]);
    assert!(invalid.validate(root()).is_err());
    let mut missing=campaign.clone();missing.worlds[0].levels[0].map_position=None;
    assert!(missing.validate(root()).is_err());
    // Old campaigns can omit the new visual fields and use ScrollList instead.
    let mut old=campaign.clone();for w in &mut old.worlds { w.map=None;for l in &mut w.levels {l.map_position=None;} }
    old.validate(root()).unwrap();
}

#[cfg(feature = "pvz-playtest-tests")]
#[test]
fn ankylosaurus_hit_has_intermediate_positions() {
    let mut r=ProjectRuntime::load_with_scene(root(),Some(Path::new("scenes/level_27.toml")),false).unwrap();
    r.game.spawn("dino_ankylosaurus",WorldPosition{x:575.,y:160.}).unwrap();
    let zombie=r.game.spawn("browncoat",WorldPosition{x:560.,y:160.}).unwrap();
    r.game.dispatch_script_events(&r.lua).unwrap();
    let mut slide=None;
    for _ in 0..120 {
        r.step().unwrap();
        if let Some(active)=r.game.script_value(Some(zombie),"impact_active") {
            if active["phase"].as_str()==Some("slide") {
                slide=Some((active["x"].as_f64().unwrap() as f32,active["dest"].as_f64().unwrap() as f32));break;
            }
        }
    }
    let (from,to)=slide.expect("dinosaur did not strike");
    near(r.game.position(zombie).unwrap().x,from);
    let mut previous=from;
    let mut finished=false;
    for _ in 0..35 {
        r.step().unwrap();let x=r.game.position(zombie).unwrap().x;
        assert!(x<=previous+0.01 && previous-x<32.,"unexpected position jump {previous} -> {x}");
        previous=x;
        if r.game.script_value(Some(zombie),"impact_active").is_none() {near(x,to);finished=true;break;}
        assert!(x>to);
    }
    assert!(finished);
}

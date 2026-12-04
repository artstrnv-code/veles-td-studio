//! Headless tests for the data models used by the new editor forms.
use pvz2_engine::{Game, GameTick, GridPosition, campaign::Campaign,
    creator::{scene_edit::SceneDraft, EntityDocument}, levels::{LevelSource, LevelTimeline, SpawnSource, WaveSource, sequence_wave},
    project::ProjectManifest, render_layers::{RenderLayer, RenderKey}, scenes::SceneObject};
use std::{cmp::Ordering, path::Path};

const SCENE: &str = r#"
id = "layout_test"
[placement]
layers = ["structures"]
[placement.layout]
columns = 9
rows = 5
left = 0.0
top = 0.0
cell_width = 64.0
cell_height = 64.0
[resources.sun]
initial = 100
capacity = 1000
"#;
fn game() -> Game {
    let mut g=Game::new(GameTick::Hz30);
    g.definitions.add_toml("id='plant'\n[stats]\nhp=100.0").unwrap();
    g.definitions.add_toml("id='zombie'\n[stats]\nhp=100.0").unwrap();
    g
}
fn actor(definition:&str,x:f32,y:f32,layer:Option<&str>)->SceneObject {
    SceneObject{definition:definition.into(),x,y,placement_layer:layer.map(str::to_owned)}
}
#[test]
fn starter_layout_snaps_claims_and_preserves_free_objects() {
    let mut draft=SceneDraft::parse(SCENE).unwrap();
    let i=draft.put_initial_object(None,actor("plant",5.,20.,Some("structures"))).unwrap();
    assert_eq!(draft.document.source.objects[i].x,32.);
    assert_eq!(draft.document.source.objects[i].y,32.);
    assert!(draft.put_initial_object(None,actor("plant",40.,40.,Some("structures"))).is_err());
    assert!(draft.put_initial_object(None,actor("plant",-1.,40.,Some("structures"))).is_err());
    draft.put_initial_object(Some(i),actor("plant",84.,40.,Some("structures"))).unwrap();
    draft.put_initial_object(None,actor("zombie",511.25,32.,None)).unwrap();
    let text=draft.to_toml().unwrap();
    let mut g=game();g.load_scene_toml(&text).unwrap();
    let cell=GridPosition{row:0,column:1};
    let plant=g.placement_grid().unwrap().occupant("structures",cell).unwrap().unwrap();
    assert_eq!(g.position(plant).unwrap().x,96.);
    let zombie=g.object_snapshots().into_iter().find(|o|o.definition.as_deref()==Some("zombie")).unwrap();
    assert_eq!(zombie.position.unwrap().x,511.25);
    assert_eq!(g.scene().resources().balance("sun").unwrap().amount,100);
    // A conflicting authored placement fails transactionally.
    let mut invalid=SceneDraft::parse(&text).unwrap();
    invalid.document.source.objects.push(actor("plant",96.,32.,Some("structures")));
    assert!(g.load_scene_toml(&invalid.to_toml().unwrap()).is_err());
    assert!(g.contains(plant));
    g.despawn(plant).unwrap();
    assert!(g.placement_grid().unwrap().occupant("structures",cell).unwrap().is_none());
    g.restart_scene().unwrap();
    assert!(g.placement_grid().unwrap().occupant("structures",cell).unwrap().is_some());
}
#[test]
fn wave_sequence_preserves_chronological_order() {
    let g=game();
    let mut wave=WaveSource{at_seconds:1.,spawns:vec![
        SpawnSource{definition:"plant".into(),x:1.,y:0.,count:2,interval_seconds:0.5,delay_seconds:0.},
        SpawnSource{definition:"zombie".into(),x:2.,y:0.,count:1,interval_seconds:0.,delay_seconds:0.},
    ]};
    sequence_wave(&mut wave,0.5);
    assert_eq!(wave.spawns[1].delay_seconds,1.);
    let mut timeline=LevelTimeline::compile_source(LevelSource{id:"test".into(),waves:vec![wave]},&g.definitions,GameTick::Hz30).unwrap();
    let mut events=vec![];for _ in 0..60{events.extend(timeline.tick());}
    assert_eq!(events.iter().map(|e|e.at_tick).collect::<Vec<_>>(),vec![30,45,60]);
    assert_eq!(events.iter().map(|e|e.position.x).collect::<Vec<_>>(),vec![1.,1.,2.]);
    assert!(timeline.finished());
}
#[test]
fn declared_layers_order_and_legacy_defaults() {
    let ground=RenderLayer{priority:200,sort_y:true};let actors=RenderLayer{priority:300,sort_y:true};
    assert_eq!(RenderKey::new(Some(&ground),0,300.,9,3).compare(&RenderKey::new(Some(&actors),0,20.,0,1)),Ordering::Less);
    assert_eq!(RenderKey::new(Some(&actors),0,20.,1,2).compare(&RenderKey::new(Some(&actors),0,20.,2,1)),Ordering::Less);
    let flat=RenderLayer{priority:100,sort_y:false};
    assert_eq!(RenderKey::new(Some(&flat),0,999.,0,9).compare(&RenderKey::new(Some(&flat),0,-999.,1,1)),Ordering::Less);
}
#[cfg(feature = "pvz-playtest-tests")]
#[test]
fn playtest_spikes_render_below_actors() {
    let root=Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/projects/pvz_playtest"));
    let m=ProjectManifest::from_toml(&std::fs::read_to_string(root.join("project.toml")).unwrap()).unwrap();
    assert!(m.render_layers["ground_objects"].priority<m.render_layers["actors"].priority);
    let mut spikes=0;
    for path in pvz2_engine::creator::list_files(root,"entities",Some("toml")).unwrap(){
        let d=EntityDocument::parse(&pvz2_engine::creator::read_document(root,&path).unwrap()).unwrap();
        if d.definition.faction=="ground_hazards" { assert_eq!(d.render_layer.as_deref(),Some("ground_objects"));spikes+=1; }
    }
    assert!(spikes>=2);
}
#[cfg(feature = "pvz-playtest-tests")]
#[test]
fn campaign_draft_roundtrip_and_validation() {
    let root=Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/projects/pvz_playtest"));
    let mut campaign=Campaign::load(root).unwrap();
    campaign.worlds[0].levels[0].map_position=Some([120.,120.]);
    let text=campaign.to_toml(root).unwrap();
    let loaded=Campaign::from_toml(root,&text).unwrap();
    assert_eq!(loaded.worlds[0].levels[0].map_position,Some([120.,120.]));
    assert_eq!(loaded.worlds.iter().map(|w|w.levels.len()).sum::<usize>(),30);
    campaign.worlds[0].levels[0].map_position=Some([-1.,0.]);
    assert!(campaign.to_toml(root).is_err());
}

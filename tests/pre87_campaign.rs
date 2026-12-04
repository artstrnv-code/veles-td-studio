use pvz2_engine::{campaign::{Campaign, Availability, Screen, ScreenStack}, scenes::SceneStatus, ui_list::ScrollList};
use std::{fs, path::PathBuf};
fn root() -> PathBuf {
    let p=std::env::temp_dir().join(format!("veles-pre87-{}",std::process::id()));
    fs::create_dir_all(p.join("scenes")).unwrap();
    fs::write(p.join("scenes/a.toml"),"").unwrap();
    fs::write(p.join("scenes/b.toml"),"").unwrap();
    fs::write(p.join("campaign.toml"),r#"
format=1
id="test"
title="Test"
[[worlds]]
id="one"
name="One"
[[worlds.levels]]
id="a"
name="A"
scene="scenes/a.toml"
[[worlds]]
id="two"
name="Two"
requires=["a"]
[[worlds.levels]]
id="b"
name="B"
scene="scenes/b.toml"
requires=["a"]
"#).unwrap();p
}
#[test]
fn progression_and_persistence() {
    let root=root();let _=fs::remove_file(root.join("campaign-progress-test.json"));
    let c=Campaign::load(&root).unwrap();let mut p=c.load_progress(&root).unwrap();
    assert_eq!(c.availability("a",&p),Availability::Available);
    assert_eq!(c.availability("b",&p),Availability::Locked);
    assert!(c.finish(&mut p,"b",SceneStatus::Victory).is_err());
    assert!(!c.finish(&mut p,"a",SceneStatus::Defeat).unwrap());
    assert!(c.finish(&mut p,"a",SceneStatus::Victory).unwrap());
    assert!(!c.finish(&mut p,"a",SceneStatus::Victory).unwrap());
    assert_eq!(c.availability("b",&p),Availability::Available);
    c.save_progress(&root,&p).unwrap();assert_eq!(c.load_progress(&root).unwrap(),p);
    assert!(c.finish(&mut p,"b",SceneStatus::Victory).unwrap());
    c.save_progress(&root,&p).unwrap();assert_eq!(c.load_progress(&root).unwrap(),p);
    let mut invalid=c.clone();invalid.worlds[0].levels[0].requires.push("b".into());assert!(invalid.validate(&root).is_err());
    invalid=c.clone();invalid.worlds[0].levels[0].scene="scenes/../campaign.toml".into();assert!(invalid.validate(&root).is_err());
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn list_bounds_and_navigation() {
    let mut list=ScrollList::default();let max=ScrollList::max_offset(10,100.,10.,300.);
    assert_eq!(max,790.);list.scroll(999.,max);assert_eq!(list.offset,max);
    list.reveal(0,100.,10.,300.,max);assert_eq!(list.offset,0.);
    list.reveal(5,100.,10.,300.,max);assert_eq!(list.offset,350.);
    let mut screen=ScreenStack{current:Screen::Playing{world:"w".into(),level:"l".into()}};
    screen.back();assert_eq!(screen.current,Screen::Levels("w".into()));screen.back();assert_eq!(screen.current,Screen::Worlds);screen.back();assert_eq!(screen.current,Screen::Main);
}
#[cfg(feature = "pvz-playtest-tests")]
#[test]
fn bundled_campaign_references_all_levels() {
    let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("projects/pvz_playtest");
    let c=Campaign::load(&root).unwrap();assert_eq!(c.worlds.iter().map(|w|w.levels.len()).sum::<usize>(),30);
}

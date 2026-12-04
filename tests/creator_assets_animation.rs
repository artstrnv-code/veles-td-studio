//! Authoring regression tests without egui/GPU dependencies.
use pvz2_engine::{creator::{self, assets, EntityDocument}, animation_catalog::AnimationCatalog};
use std::{fs, path::{Path,PathBuf}, time::{SystemTime,UNIX_EPOCH}};

struct Temp(PathBuf);
impl Temp {
    fn new()->Self {
        let nonce=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path=std::env::temp_dir().join(format!("veles_pre54_{}_{nonce}",std::process::id()));
        fs::create_dir(&path).unwrap();Self(path)
    }
}
impl Drop for Temp {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn demo()->PathBuf {Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/creator_demo")}

#[test]
fn asset_browser_lists_folders_and_import_never_overwrites(){
    let temp=Temp::new();let root=temp.0.join("project");fs::create_dir_all(root.join("assets/textures")).unwrap();
    let source=temp.0.join("external.png");fs::write(&source,b"first").unwrap();
    let folders=assets::asset_entries(&root,Path::new("assets")).unwrap();
    assert_eq!(folders.len(),1);assert!(folders[0].directory);
    let imported=assets::import_asset(&root,&folders[0].path,&source).unwrap();
    assert_eq!(imported,Path::new("assets/textures/external.png"));
    fs::write(&source,b"second").unwrap();
    assert!(assets::import_asset(&root,&folders[0].path,&source).is_err());
    assert_eq!(fs::read(root.join(&imported)).unwrap(),b"first".to_vec());
    assert_eq!(assets::asset_entries(&root,&folders[0].path).unwrap().len(),1);
}
#[test]
fn folders_and_asset_resolution_reject_traversal(){
    let temp=Temp::new();let root=&temp.0;fs::create_dir(root.join("assets")).unwrap();
    let folder=assets::create_asset_folder(root,Path::new("assets"),"textures").unwrap();
    assert_eq!(folder,Path::new("assets/textures"));
    for bad in ["..","../escape","nested/folder","nested\\folder","C:",".hidden"]{
        assert!(assets::create_asset_folder(root,Path::new("assets"),bad).is_err());
    }
    assert!(assets::asset_entries(root,Path::new("assets/..")).is_err());
    assert!(assets::asset_file(root,Path::new("assets/textures")).is_err());
    assert!(assets::create_asset_folder(root,Path::new("assets"),"textures").is_err());
}
#[cfg(unix)]
#[test]
fn asset_symlinks_are_not_followed(){
    let temp=Temp::new();let root=temp.0.join("project");fs::create_dir_all(root.join("assets")).unwrap();
    std::os::unix::fs::symlink(&temp.0,root.join("assets/link")).unwrap();
    assert!(assets::asset_entries(&root,Path::new("assets/link")).is_err());
    assert!(assets::asset_entries(&root,Path::new("assets")).unwrap().is_empty());
}
#[test]
fn visual_draft_preserves_other_fields_and_validates(){
    let root=demo();let text=creator::read_document(&root,Path::new("entities/shooter.toml")).unwrap();
    let changed=creator::with_entity_visual(&text,0.75,[12.,34.]).unwrap();
    let doc=EntityDocument::parse(&changed).unwrap();
    assert_eq!(doc.visual_scale,0.75);assert_eq!(doc.visual_origin,[12.,34.]);assert_eq!(doc.inventory.unwrap().cost,100);
    let mut before:toml::Table=toml::from_str(&text).unwrap();let mut after:toml::Table=toml::from_str(&changed).unwrap();
    before.remove("visual");after.remove("visual");assert_eq!(before,after);
    assert!(creator::with_entity_visual(&text,0.,[0.,0.]).is_err());
    assert_eq!(creator::read_document(&root,Path::new("entities/shooter.toml")).unwrap(),text);
}
#[test]
fn preview_player_uses_catalog_profile_and_independent_playback(){
    let root=demo();let source=creator::read_document(&root,Path::new("assets/animations/catalog.toml")).unwrap();
    let catalog=AnimationCatalog::load(&root,&source).unwrap();
    let mut first=catalog.preview_player("walker").unwrap();let other=catalog.preview_player("walker").unwrap();
    assert_eq!(catalog.initial_clip("walker"),Some("idle"));assert_eq!(first.frame,other.frame);
    first.play("walk",true).unwrap();assert_eq!(first.start_frame,first.asset.main.labels["walk"]);
    let initial=first.frame;first.set_paused(true);first.advance(1.).unwrap();assert_eq!(first.frame,initial);
    first.set_paused(false);first.advance(1.1/f64::from(first.asset.main.fps)).unwrap();assert_eq!(first.frame,initial+1);
    assert_eq!(other.frame,other.asset.main.labels["idle"]);
    assert!(!first.render_sprites().unwrap().is_empty());
    assert!(catalog.preview_player("missing").is_err());
}

//! Entity authoring checks without eframe or a GPU.
use pvz2_engine::{creator::{self, EntityDocument, entity_edit::*}, animation_catalog::AnimationCatalog};
use std::path::Path;
fn root()->&'static Path {Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/projects/creator_demo"))}

#[test]
fn declared_defaults_are_optional_and_typed(){
    let params=component_defaults("-- @param amount = 25\n-- @param name = 'sun'\n-- @param enabled = true\nreturn function() end").unwrap();
    assert_eq!(params["amount"].as_integer(),Some(25));
    assert_eq!(params["name"].as_str(),Some("sun"));
    assert_eq!(params["enabled"].as_bool(),Some(true));
    assert!(component_defaults("-- @param x = 1\n-- @param x = 2").is_err());
    assert!(component_defaults("-- @param script = 'bad.lua'").is_err());
    assert!(component_defaults("-- @param x =").is_err());
}
#[test]
fn attachment_keeps_other_data_and_disallows_overwrite(){
    let raw=include_str!("../projects/creator_demo/entities/shooter.toml");
    let mut table:toml::Table=toml::from_str(raw).unwrap();
    let old=table.clone();
    let defaults=component_defaults(include_str!("../projects/creator_demo/components/collider.lua")).unwrap();
    add_component(&mut table,"hitbox",Path::new("components/collider.lua"),defaults.clone()).unwrap();
    assert!(add_component(&mut table,"hitbox",Path::new("components/counter.lua"),defaults).is_err());
    assert!(add_component(&mut table,"bad",Path::new("components/../escape.lua"),toml::Table::new()).is_err());
    for (k,v) in &old{if k!="components"{assert_eq!(table.get(k),Some(v));}}
    let text=toml::to_string_pretty(&table).unwrap();
    let parsed=validate_entity(root(),&text).unwrap();
    assert!(parsed.components.iter().any(|c|c.path==Path::new("components/collider.lua")));
}
#[test]
fn syntax_check_does_not_execute_script(){
    assert!(validate_lua("error('must not run')", "test.lua").is_ok());
    assert!(validate_lua("return function(\n", "test.lua").is_err());
    assert!(validate_lua("return function(id, params) return {} end", "test.lua").is_ok());
}
#[test]
fn schema_checks_bad_stats_missing_scripts_and_assets(){
    let raw=include_str!("../projects/creator_demo/entities/shooter.toml");
    assert!(validate_entity(root(),raw).is_ok());
    assert!(validate_entity(root(),&raw.replace("hp = 120.0","hp = -120.0")).is_err());
    assert!(validate_entity(root(),&raw.replace("[components.ranged_attack]","[components.missing]")).is_err());
    assert!(validate_entity(root(),&raw.replace("[visual]","[visual]\ntexture = 'assets/missing.png'")).is_err());
}
#[test]
fn animation_profile_uses_original_catalog_and_fails_atomically(){
    let raw=creator::read_document(root(),Path::new("assets/animations/catalog.toml")).unwrap();
    let mut catalog=AnimationCatalog::load(root(),&raw).unwrap();
    assert!(catalog.assign_profiles([("new_actor","shooter"),("other","missing")]).is_err());
    assert!(!catalog.contains("new_actor"));
    catalog.assign_profiles([("new_actor","shooter"),("shooter","walker")]).unwrap();
    assert!(catalog.preview_player("new_actor").is_ok());
    assert_eq!(catalog.initial_clip("new_actor"),Some("idle"));
    let source=include_str!("../projects/creator_demo/entities/shooter.toml").replace("[visual]","[visual]\nanimation_profile = 'walker'");
    let doc=validate_entity(root(),&source).unwrap();
    assert_eq!(doc.animation_profile.as_deref(),Some("walker"));
    assert!(validate_entity(root(),&source.replace("animation_profile = 'walker'","animation_profile = 'missing'")).is_err());
    assert!(EntityDocument::parse(&source).is_ok());
}

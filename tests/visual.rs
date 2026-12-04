//! Headless contract tests for the graphics data bridge; no window or GPU needed.
use pvz2_engine::{animation::AnimationPlayer, pam_import::import_pam_json, visual::AtlasResolver};
use std::sync::Arc;

#[test]
fn empty_manifest_is_explicit_and_valid() {
    let manifest = include_str!("../projects/pvz_demo/content/atlas_manifest.toml");
    let map = AtlasResolver::from_toml(manifest).unwrap();
    assert_eq!(
        map.len(),
        0,
        "placeholder atlas must not contain invented UVs"
    );
}

#[test]
fn original_pam_emits_resolvable_resource_ids() {
    let asset = Arc::new(
        import_pam_json(include_str!("../projects/pvz_demo/content/animations/peashooter.pam.json")).unwrap(),
    );
    let mut player = AnimationPlayer::new(asset);
    player.play("idle", true).unwrap();
    let mut parts_seen = 0;
    for _ in 0..30 {
        player.advance(1.0 / 30.0).unwrap();
        let parts = player.render_sprites().unwrap();
        parts_seen += parts.len();
        assert!(parts.iter().all(|p| !p.resource_id.is_empty()));
    }
    assert!(parts_seen > 0, "original PAM must produce visual layers");
}

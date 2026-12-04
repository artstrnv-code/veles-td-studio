//! pre24.2: exact PAM mesh geometry, animated attachment and Conehead restart profile.
use pvz2_engine::{Game, GameTick, WorldPosition, animation_catalog::AnimationCatalog,
    animation::Affine2, visual::{AtlasRegion, AtlasResolver, pam_affine_quad,
        AttachmentRegistry}};
use std::path::Path;

#[test]
fn affine_quad_preserves_shear_and_uvs() {
    let part = pvz2_engine::animation::DrawSprite {
        resource_id: "test-image".into(),
        transform: Affine2 { a: 1., b: 0.25, c: 0.6, d: 1., tx: 7., ty: -2. },
        color: [1.; 4], additive: false, layer_order: vec![0], sprite_path: vec![],
    };
    let region = AtlasRegion { id: "test-image".into(), texture: "atlas.png".into(),
        rect: [10., 20., 32., 64.], logical_size: Some([40., 20.]) };
    let quad = pam_affine_quad(&part, &region, [256., 256.], [100., 200.], [400., 500.]).unwrap();
    // TL = game (107,198) => Bevy (-93,52).
    assert_eq!(quad.positions[0], [-93., 52., 0.]);
    // TR includes both X and Y components of the full matrix.
    assert_eq!(quad.positions[1], [-53., 42., 0.]);
    // BL includes the X shear: +0.6*20, Y +20.
    assert_eq!(quad.positions[3], [-81., 32., 0.]);
    assert_eq!(quad.uv[0], [10./256., 20./256.]);
    assert_eq!(quad.uv[2], [42./256., 84./256.]);
}

#[test]
fn mirrored_quad_reverses_winding_without_losing_reflection() {
    let part = pvz2_engine::animation::DrawSprite {
        resource_id: "x".into(),
        transform: Affine2 { a: -1., b: 0., c: 0., d: 1., tx: 50., ty: 0. },
        color: [1.; 4], additive: false, layer_order: vec![0], sprite_path: vec![],
    };
    let region = AtlasRegion { id: "x".into(), texture: "atlas.png".into(),
        rect: [0., 0., 20., 20.], logical_size: None };
    let quad = pam_affine_quad(&part, &region, [100., 100.], [0., 0.], [100., 100.]).unwrap();
    assert_eq!(quad.positions[1][0], -20.);
    assert_eq!(quad.indices, [0,1,3,1,2,3]);
}

fn scene() -> (Game, pvz2_engine::api::ObjectId, pvz2_engine::api::ObjectId, AtlasResolver) {
    let catalog = AnimationCatalog::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")),
        include_str!("../projects/pvz_demo/content/animations/original_combat.toml")).unwrap();
    let atlas = AtlasResolver::from_toml(include_str!("../projects/pvz_demo/content/atlas_manifest_exact.toml")).unwrap();
    let mut game = Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml")).unwrap();
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml")).unwrap();
    let plant = catalog.spawn(&mut game, "base:peashooter", WorldPosition{x:320., y:340.}).unwrap();
    let zombie = catalog.spawn(&mut game, "base:browncoat", WorldPosition{x:825., y:340.}).unwrap();
    (game, plant, zombie, atlas)
}

#[test]
fn real_peashooter_has_animated_muzzle_socket_on_attack_frame() {
    let (mut game, plant, _, atlas) = scene();
    let attachments = AttachmentRegistry::from_toml(
        include_str!("../projects/pvz_demo/content/animations/original_attachments.toml")).unwrap();
    game.play_animation(plant, "attack", false).unwrap();
    for _ in 0..16 { game.step().unwrap(); }
    let draw = game.draw_sprites(plant).unwrap();
    assert!(draw.iter().any(|d| d.sprite_path.iter().any(|s| s == "peashooter_mouth")));
    let p = game.position(plant).unwrap();
    let [x,y] = attachments.resolve("base:peashooter", "muzzle", draw, &atlas, [p.x,p.y]).unwrap();
    assert!(x.is_finite() && y.is_finite());
    // Original PAM offset is substantial; it is not a fixed entity-center offset.
    assert!(x-p.x > 100. && x-p.x < 450.);
    assert!(y-p.y > 50. && y-p.y < 350.);
}

#[test]
fn cone_profile_is_instance_local_and_reversible() {
    let (mut game, _, zombie, _) = scene();
    game.step().unwrap();
    let original_count = game.draw_sprites(zombie).unwrap().len();
    game.set_animation_sprite_visible(zombie, "zombie_armor_cone_norm", true).unwrap();
    assert_eq!(game.draw_sprites(zombie).unwrap().len(), original_count + 1);
    game.set_animation_sprite_visible(zombie, "zombie_armor_cone_norm", false).unwrap();
    assert_eq!(game.draw_sprites(zombie).unwrap().len(), original_count);
}

#[test]
fn reject_bad_socket_configuration_and_missing_sprite() {
    assert!(AttachmentRegistry::from_toml(
        "[[attachment]]\ndefinition='demo'\nname='bad'\nsprite='x'\npoint=[1e999, 0.5]"
    ).is_err());
    let attachments = AttachmentRegistry::from_toml(
        "[[attachment]]\ndefinition='demo'\nname='muzzle'\nsprite='missing'\npoint=[1.0,0.5]"
    ).unwrap();
    assert!(attachments.resolve("demo", "muzzle", &[], &AtlasResolver::default(), [0.,0.]).is_none());
}

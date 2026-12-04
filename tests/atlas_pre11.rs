//! Offline checks: no renderer or GPU required.
//! NOTE: region geometry is pixel-grounded; mapping identity remains tentative.
use pvz2_engine::{pam_import::import_pam_json, visual::AtlasResolver};
use std::collections::HashSet;

#[test]
fn candidate_manifest_covers_every_peashooter_image() {
    let animation = import_pam_json(include_str!("../projects/pvz_demo/content/animations/peashooter.pam.json"))
        .expect("PAM sample must decode");
    let atlas = AtlasResolver::from_toml(include_str!("../projects/pvz_demo/content/atlas_manifest.toml"))
        .expect("manifest must parse");
    assert_eq!(animation.images.len(), 37);
    assert_eq!(atlas.len(), animation.images.len());
    for image in &animation.images {
        assert!(
            atlas.resolve(&image.resource_id).is_some(),
            "unmapped {}",
            image.resource_id
        );
    }
}

#[test]
fn candidate_rectangles_fit_the_bundled_png_and_do_not_overlap() {
    let atlas = AtlasResolver::from_toml(include_str!("../projects/pvz_demo/content/atlas_manifest.toml"))
        .expect("manifest must parse");
    let animation =
        import_pam_json(include_str!("../projects/pvz_demo/content/animations/peashooter.pam.json")).unwrap();
    let bytes = include_bytes!("../projects/pvz_demo/assets/atlases/PlantPeashooter_1536_00.png");
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_eq!(&bytes[12..16], b"IHDR");
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap()) as f32;
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap()) as f32;
    let mut occupied = HashSet::new();
    for entry in animation.images {
        let r = atlas.resolve(&entry.resource_id).unwrap();
        assert_eq!(r.texture, "atlases/PlantPeashooter_1536_00.png");
        let [x, y, w, h] = r.rect;
        assert!(
            x + w <= width && y + h <= height,
            "out of bounds: {}",
            entry.resource_id
        );
        for py in (y as u32)..((y + h) as u32) {
            for px in (x as u32)..((x + w) as u32) {
                assert!(occupied.insert((px, py)), "overlapping sprite rectangles");
            }
        }
    }
}

#[test]
fn pam_logical_sizes_are_kept_separate_from_png_crop_sizes() {
    let atlas = AtlasResolver::from_toml(include_str!("../projects/pvz_demo/content/atlas_manifest.toml"))
        .expect("manifest must parse");
    let pam: serde_json::Value =
        serde_json::from_str(include_str!("../projects/pvz_demo/content/animations/peashooter.pam.json"))
            .expect("PAM JSON must parse");
    for image in pam["image"].as_array().unwrap() {
        let id = image["name"].as_str().unwrap();
        let size = &image["size"];
        let region = atlas.resolve(id).expect("image needs region");
        assert_eq!(
            region.logical_size,
            Some([
                size[0].as_f64().unwrap() as f32,
                size[1].as_f64().unwrap() as f32,
            ]),
            "bad logical dimensions for {id}"
        );
    }
}

#[test]
fn optional_outfits_are_distinct_from_base_parts() {
    use pvz2_engine::animation::ResourceRef;
    let animation = import_pam_json(include_str!("../projects/pvz_demo/content/animations/peashooter.pam.json"))
        .expect("PAM must load");
    let mut outfits = HashSet::new();
    for sprite in &animation.sprites {
        if sprite.name.starts_with("custom_") {
            for frame in &sprite.frames {
                for (_, layer) in &frame.layers {
                    if let ResourceRef::Image(id) = &layer.resource {
                        outfits.insert(*id);
                    }
                }
            }
        }
    }
    assert_eq!(outfits.len(), 8, "PAM contains eight optional costumes");
    assert!(outfits.iter().all(|id| *id >= 6 && *id <= 13));
}

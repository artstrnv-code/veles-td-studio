//! Headless preflight for graphics data, before compiling the optional Bevy renderer.
//! Usage: cargo run --example visual_data_check
use pvz2_engine::{animation::AnimationPlayer, pam_import::import_pam_json, visual::AtlasResolver};
use std::{process::ExitCode, sync::Arc};

fn main() -> ExitCode {
    let run = (|| -> Result<(), String> {
        let asset = Arc::new(import_pam_json(include_str!(
            "../projects/pvz_demo/content/animations/peashooter.pam.json"
        ))?);
        println!("[PAM] Import: OK ({} images)", asset.images.len());
        let mut player = AnimationPlayer::new(asset);
        player.play("idle", true)?;
        let mut layer_count = 0;
        for _ in 0..30 {
            player.advance(1.0 / 30.0)?;
            layer_count += player.render_sprites()?.len();
        }
        if layer_count == 0 {
            return Err("PAM produced no layers".into());
        }
        println!("[ANIMATION] 30 fixed steps: OK ({layer_count} parts in total)");
        let manifest =
            std::fs::read_to_string("projects/pvz_demo/content/atlas_manifest.toml").map_err(|e| e.to_string())?;
        let atlas = AtlasResolver::from_toml(&manifest)?;
        let missing: Vec<_> = player
            .asset
            .images
            .iter()
            .filter(|image| atlas.resolve(&image.resource_id).is_none())
            .map(|image| image.resource_id.as_str())
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "missing {} PAM image mappings: {}",
                missing.len(),
                missing.join(", ")
            ));
        }
        println!(
            "[ATLAS] Experimental candidate manifest: {} regions, all {} PAM images covered",
            atlas.len(),
            player.asset.images.len()
        );
        Ok(())
    })();
    match run {
        Ok(()) => {
            println!("\nTEST SUCCESS\nPassed: 3\nFailed: 0");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("\nTEST FAILED\n{error}");
            ExitCode::FAILURE
        }
    }
}

//! Inspect original Peashooter PAM animation without starting a graphics window.
//! Run after dependencies are available: cargo run --example pam_peashooter
use pvz2_engine::{animation::AnimationPlayer, pam_import::import_pam_json};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = include_str!("../projects/pvz_demo/content/animations/peashooter.pam.json");
    let asset = Arc::new(import_pam_json(data)?);
    println!(
        "PAM: {} images, {} nested sprites, {} main frames",
        asset.images.len(),
        asset.sprites.len(),
        asset.main.frames.len()
    );
    let mut player = AnimationPlayer::new(asset);
    player.play("idle", true)?;
    for _ in 0..30 {
        player.advance(1.0 / 30.0)?;
        let parts = player.render_sprites()?;
        for event in player.drain_events() {
            println!("frame {}: {}({})", event.frame, event.name, event.payload);
        }
        println!("frame {}: {} render parts", player.frame, parts.len());
    }
    Ok(())
}

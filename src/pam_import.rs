//! Offline import of decoded PvZ2 PAM v6 JSON. Never parse this format in gameplay ticks.
//! Original binary PAM -> archival JSON -> prepared AnimationAsset -> AnimationPlayer.
use crate::animation::{
    Affine2, AnimationAsset, FrameDelta, FrameEvent, ImageAsset, LayerState, ResourceRef,
    SpriteTimeline, bake_timeline,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct PamFile {
    image: Vec<PamImage>,
    sprite: Vec<PamSprite>,
    main_sprite: PamSprite,
}
#[derive(Deserialize)]
struct PamImage {
    name: String,
    transform: Vec<f32>,
}
#[derive(Deserialize)]
struct PamSprite {
    #[serde(default)]
    name: String,
    frame_rate: f32,
    frame: Vec<PamFrame>,
}
#[derive(Default, Deserialize)]
struct PamFrame {
    label: Option<String>,
    #[serde(default)]
    stop: bool,
    #[serde(default)]
    command: Vec<Vec<String>>,
    #[serde(default)]
    remove: Vec<PamRemove>,
    #[serde(default)]
    append: Vec<PamAppend>,
    #[serde(default)]
    change: Vec<PamChange>,
}
#[derive(Deserialize)]
struct PamRemove {
    index: u32,
}
#[derive(Deserialize)]
struct PamAppend {
    index: u32,
    resource: usize,
    #[serde(default)]
    sprite: bool,
    #[serde(default)]
    additive: bool,
    #[serde(default = "default_one")]
    time_scale: f32,
}
#[derive(Deserialize)]
struct PamChange {
    index: u32,
    transform: Option<Vec<f32>>,
    color: Option<Vec<f32>>,
    sprite_frame_number: Option<usize>,
}
fn default_one() -> f32 {
    1.0
}

fn timeline(sprite: PamSprite) -> Result<SpriteTimeline, String> {
    let mut deltas = Vec::with_capacity(sprite.frame.len());
    for (number, frame) in sprite.frame.into_iter().enumerate() {
        let mut delta = FrameDelta {
            label: frame.label,
            stop: frame.stop,
            ..FrameDelta::default()
        };
        delta.remove = frame.remove.into_iter().map(|r| r.index).collect();
        for a in frame.append {
            if !a.time_scale.is_finite() || a.time_scale < 0.0 {
                return Err("invalid nested animation time scale".into());
            }
            delta.append.push((
                a.index,
                LayerState {
                    resource: if a.sprite {
                        ResourceRef::Sprite(a.resource)
                    } else {
                        ResourceRef::Image(a.resource)
                    },
                    transform: Affine2::IDENTITY,
                    color: [1.; 4],
                    additive: a.additive,
                    time_scale: a.time_scale,
                    start_frame: number,
                    sprite_frame_override: None,
                },
            ));
        }
        for c in frame.change {
            // PAM uses an optional transform; preserve previous value if omitted.
            // An absent transform is marked by special sentinel and resolved by bake below.
            let transform = match c.transform {
                Some(v) => Some(Affine2::from_pam(&v)?),
                None => None,
            };
            let color = match c.color {
                Some(v) => {
                    if v.len() != 4 || v.iter().any(|x| !x.is_finite()) {
                        return Err("invalid PAM RGBA transform".into());
                    }
                    Some([v[0], v[1], v[2], v[3]])
                }
                None => None,
            };
            delta
                .change
                .push((c.index, transform, color, c.sprite_frame_number));
        }
        delta.events = frame
            .command
            .into_iter()
            .map(|c| FrameEvent {
                name: c.first().cloned().unwrap_or_default(),
                payload: c.get(1).cloned().unwrap_or_default(),
            })
            .collect();
        deltas.push(delta);
    }
    bake_timeline(sprite.name, sprite.frame_rate, deltas)
}

pub fn import_pam_json(json: &str) -> Result<AnimationAsset, String> {
    let pam: PamFile = serde_json::from_str(json).map_err(|e| format!("PAM JSON parse: {e}"))?;
    let images = pam
        .image
        .into_iter()
        .map(|i| {
            Ok(ImageAsset {
                // Keep the full original ID; a future atlas manifest maps it to UV coordinates.
                resource_id: i.name,
                initial_transform: Affine2::from_pam(&i.transform)?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let sprites = pam
        .sprite
        .into_iter()
        .map(timeline)
        .collect::<Result<Vec<_>, _>>()?;
    let main = timeline(pam.main_sprite)?;
    let result = AnimationAsset {
        images,
        sprites,
        main,
    };
    // Validate every static resource ref during content import, not at rendering time.
    for sprite in result.sprites.iter().chain(std::iter::once(&result.main)) {
        for frame in &sprite.frames {
            for (_, layer) in &frame.layers {
                let valid = match layer.resource {
                    ResourceRef::Image(i) => i < result.images.len(),
                    ResourceRef::Sprite(i) => i < result.sprites.len(),
                };
                if !valid {
                    return Err(format!("invalid resource in PAM sprite '{}'", sprite.name));
                }
            }
        }
    }
    Ok(result)
}

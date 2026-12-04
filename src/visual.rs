//! Renderer-neutral bridge: prepared PAM draw calls -> validated atlas regions.
//! The manifest is an authoring format. Resolve it once during scene loading,
//! never in the simulation loop. No assumptions are made about original UVs.
use crate::animation::{Affine2, DrawSprite};
use serde::Deserialize;
use std::collections::HashMap;

/// Rotation and signed scales for a PAM 2D affine transform in Bevy's
/// y-up coordinates. A negative determinant is a *reflection*; dropping the
/// sign turns a mirrored hand/leaf into an unmirrored one. A Sprite+Transform
/// cannot express shear; `shear` reports the discarded component for diagnostics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpriteTransform2d {
    pub rotation_radians: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub shear: f32,
}

pub fn decompose_pam_transform(m: Affine2) -> Result<SpriteTransform2d, String> {
    let scale_x = m.a.hypot(m.b);
    if !scale_x.is_finite() || scale_x <= 0.000001 {
        return Err("degenerate PAM transform X axis".into());
    }
    let det = m.a * m.d - m.b * m.c;
    if !det.is_finite() || det.abs() <= 0.000000001 {
        return Err("degenerate PAM transform determinant".into());
    }
    let scale_y = det / scale_x;
    // Projection of the second axis onto the first, normalized by X scale.
    let shear = (m.a * m.c + m.b * m.d) / scale_x;
    Ok(SpriteTransform2d {
        rotation_radians: -m.b.atan2(m.a), scale_x, scale_y, shear,
    })
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct AtlasRegion {
    /// Exact PAM resource ID, including the portion after the `|` separator.
    pub id: String,
    /// Image relative to Bevy's `assets/` directory.
    pub texture: String,
    /// Pixel coordinates in the source atlas: [left, top, width, height].
    pub rect: [f32; 4],
    /// Original PAM sprite dimensions. The atlas PNG may have a different
    /// pixel density; never use its crop dimensions as logical world units.
    #[serde(default)]
    pub logical_size: Option<[f32; 2]>,
}

impl AtlasRegion {
    /// Size of the rendered quad in PAM coordinate units.
    pub fn draw_size(&self) -> [f32; 2] {
        self.logical_size.unwrap_or([self.rect[2], self.rect[3]])
    }
}

/// PAM transforms position the image's *local top-left*, whereas Bevy's
/// `Sprite` is centred on its `Transform`. Convert that anchor once, *after*
/// composing all parent/child/image matrices. A rotation/shear affects the
/// centre offset too; simply adding half the width to tx is incorrect.
pub fn image_center_transform(source: Affine2, logical_size: [f32; 2]) -> Affine2 {
    let [half_w, half_h] = [logical_size[0] * 0.5, logical_size[1] * 0.5];
    Affine2 {
        tx: source.tx + source.a * half_w + source.c * half_h,
        ty: source.ty + source.b * half_w + source.d * half_h,
        ..source
    }
}

#[derive(Clone, Debug, Deserialize, Default)]
pub struct AtlasManifest {
    #[serde(default, rename = "region")]
    pub regions: Vec<AtlasRegion>,
}

#[derive(Clone, Debug, Default)]
pub struct AtlasResolver {
    regions: HashMap<String, AtlasRegion>,
}

impl AtlasResolver {
    pub fn from_toml(source: &str) -> Result<Self, String> {
        let manifest: AtlasManifest =
            toml::from_str(source).map_err(|error| format!("atlas manifest TOML: {error}"))?;
        let mut regions = HashMap::with_capacity(manifest.regions.len());
        for entry in manifest.regions {
            let [x, y, w, h] = entry.rect;
            if entry.id.trim().is_empty() || entry.texture.trim().is_empty() {
                return Err("atlas resource ID and texture path must not be empty".into());
            }
            // Absolute paths and parent traversal must not escape assets/.
            let path = std::path::Path::new(&entry.texture);
            if path.is_absolute()
                || path
                    .components()
                    .any(|c| !matches!(c, std::path::Component::Normal(_)))
            {
                return Err(format!("unsafe atlas texture path: {}", entry.texture));
            }
            if let Some([width, height]) = entry.logical_size {
                if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
                    return Err(format!("invalid PAM logical size: {}", entry.id));
                }
            }
            if [x, y, w, h].iter().any(|v| !v.is_finite())
                || x < 0.0
                || y < 0.0
                || w <= 0.0
                || h <= 0.0
            {
                return Err(format!("invalid atlas region: {}", entry.id));
            }
            let key = entry.id.clone();
            if regions.insert(key.clone(), entry).is_some() {
                return Err(format!("duplicate atlas resource: {key}"));
            }
        }
        Ok(Self { regions })
    }

    pub fn resolve(&self, id: &str) -> Option<&AtlasRegion> {
        self.regions.get(id)
    }

    pub fn len(&self) -> usize {
        self.regions.len()
    }
    pub fn regions(&self) -> impl Iterator<Item = &AtlasRegion> { self.regions.values() }
}

/// Interpolation only matches identical resource and layer path. If the topology
/// changed at the next keyframe, the current frame is retained (no false blend).
pub fn interpolate_draw_lists(
    previous: &[DrawSprite],
    next: &[DrawSprite],
    alpha: f32,
) -> Vec<DrawSprite> {
    let t = alpha.clamp(0.0, 1.0);
    let next_by_key: HashMap<(&str, &[u32]), &DrawSprite> = next
        .iter()
        .map(|sprite| {
            (
                (sprite.resource_id.as_str(), sprite.layer_order.as_slice()),
                sprite,
            )
        })
        .collect();
    previous
        .iter()
        .map(|item| {
            let Some(target) =
                next_by_key.get(&(item.resource_id.as_str(), item.layer_order.as_slice()))
            else {
                return item.clone();
            };
            let lerp = |a: f32, b: f32| a + (b - a) * t;
            DrawSprite {
                resource_id: item.resource_id.clone(),
                layer_order: item.layer_order.clone(),
                sprite_path: item.sprite_path.clone(),
                additive: item.additive,
                transform: Affine2 {
                    a: lerp(item.transform.a, target.transform.a),
                    b: lerp(item.transform.b, target.transform.b),
                    c: lerp(item.transform.c, target.transform.c),
                    d: lerp(item.transform.d, target.transform.d),
                    tx: lerp(item.transform.tx, target.transform.tx),
                    ty: lerp(item.transform.ty, target.transform.ty),
                },
                color: std::array::from_fn(|i| lerp(item.color[i], target.color[i])),
            }
        })
        .collect()
}

/// One PAM sprite's four vertices (world y-up) and matching atlas UVs.
/// The *entire* nested affine matrix is applied to the corners, so the mesh
/// represents rotations, reflections and shear without approximation.
#[derive(Clone, Debug, PartialEq)]
pub struct PamQuad {
    pub positions: [[f32; 3]; 4],
    pub uv: [[f32; 2]; 4],
    pub indices: [u32; 6],
}

/// Build a quad from its original PAM top-left-coordinate affine transform.
/// `world_origin` is the game entity position, in y-down game coordinates.
/// `viewport` maps the game coordinates into Bevy's centered y-up world.
pub fn pam_affine_quad(
    draw: &DrawSprite,
    region: &AtlasRegion,
    texture_size: [f32; 2],
    world_origin: [f32; 2],
    viewport: [f32; 2],
) -> Result<PamQuad, String> {
    let [tw, th] = texture_size;
    let [x, y, uwidth, uheight] = region.rect;
    let [width, height] = region.draw_size();
    if !tw.is_finite() || !th.is_finite() || tw <= 0. || th <= 0.
        || x + uwidth > tw + 0.01 || y + uheight > th + 0.01
        || !world_origin.iter().all(|v| v.is_finite())
    {
        return Err(format!("invalid atlas dimensions or game position for {}", region.id));
    }
    let m = draw.transform;
    let corners = [(0., 0.), (width, 0.), (width, height), (0., height)];
    let mut positions = [[0.; 3]; 4];
    for (i, (cx, cy)) in corners.into_iter().enumerate() {
        let px = m.a * cx + m.c * cy + m.tx + world_origin[0] - viewport[0] * 0.5;
        let py = viewport[1] * 0.5 - (m.b * cx + m.d * cy + m.ty + world_origin[1]);
        if !px.is_finite() || !py.is_finite() {
            return Err(format!("non-finite PAM vertex for {}", region.id));
        }
        positions[i] = [px, py, 0.];
    }
    let uv = [
        [x / tw, y / th],
        [(x + uwidth) / tw, y / th],
        [(x + uwidth) / tw, (y + uheight) / th],
        [x / tw, (y + uheight) / th],
    ];
    let determinant = m.a * m.d - m.b * m.c;
    if !determinant.is_finite() || determinant.abs() < 1.0e-9 {
        return Err(format!("degenerate PAM matrix for {}", region.id));
    }
    // Preserve front-face winding when mirroring through a negative determinant.
    let indices = if determinant >= 0. {
        [0, 3, 1, 1, 3, 2]
    } else {
        [0, 1, 3, 1, 2, 3]
    };
    Ok(PamQuad { positions, uv, indices })
}

/// Source-side definition of a named attachment, independent of Bevy and any
/// particular plant or zombie. `point` is normalized to the part's logical size;
/// coordinates outside [0,1] can be used for a muzzle just beyond an image edge.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct PamAttachment {
    pub name: String,
    pub sprite: String,
    pub point: [f32; 2],
    #[serde(default)]
    pub offset: [f32; 2],
}

#[derive(Deserialize)]
struct AttachmentManifest {
    #[serde(default, rename = "attachment")]
    entries: Vec<AttachmentEntry>,
}
#[derive(Deserialize)]
struct AttachmentEntry {
    definition: String,
    #[serde(flatten)]
    attachment: PamAttachment,
}

/// Data-driven socket registry: definition ID + socket name -> nested PAM slot.
#[derive(Default)]
pub struct AttachmentRegistry {
    entries: HashMap<(String, String), PamAttachment>,
}
impl AttachmentRegistry {
    pub fn from_toml(source: &str) -> Result<Self, String> {
        let config: AttachmentManifest = toml::from_str(source)
            .map_err(|e| format!("attachment TOML: {e}"))?;
        let mut entries = HashMap::new();
        for item in config.entries {
            let socket = item.attachment;
            if item.definition.trim().is_empty() || socket.name.trim().is_empty()
                || socket.sprite.trim().is_empty()
                || socket.point.iter().chain(socket.offset.iter()).any(|v| !v.is_finite())
            { return Err("invalid PAM attachment name, sprite or coordinates".into()); }
            let key = (item.definition, socket.name.clone());
            if entries.insert(key.clone(), socket).is_some() {
                return Err(format!("duplicate attachment {} for {}", key.1, key.0));
            }
        }
        Ok(Self { entries })
    }
    pub fn resolve(
        &self, definition: &str, name: &str, draw: &[DrawSprite],
        atlas: &AtlasResolver, object_position: [f32; 2],
    ) -> Option<[f32; 2]> {
        let attachment = self.entries.get(&(definition.to_owned(), name.to_owned()))?;
        // A socket follows the actual current frame and all parent sprite transforms.
        // Select the first visible image in the named nested sprite. This is
        // deterministic because draw list ordering comes from PAM layer order.
        let part = draw.iter().find(|part| part.sprite_path.iter().any(|name| name == &attachment.sprite))?;
        let region = atlas.resolve(&part.resource_id)?;
        let size = region.draw_size();
        let x = attachment.point[0] * size[0] + attachment.offset[0];
        let y = attachment.point[1] * size[1] + attachment.offset[1];
        let m = part.transform;
        Some([
            object_position[0] + m.a*x + m.c*y + m.tx,
            object_position[1] + m.b*x + m.d*y + m.ty,
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reflection_sign_is_preserved() {
        let mirrored = Affine2 { a: -1., b: 0., c: 0., d: 1., tx: 0., ty: 0. };
        let value = decompose_pam_transform(mirrored).unwrap();
        assert!(value.scale_y < 0.);
        assert!(value.shear.abs() < 0.00001);
    }
    #[test]
    fn shear_is_reported_for_renderer_diagnostics() {
        let value = decompose_pam_transform(Affine2 { a: 1., b: 0., c: 0.5, d: 1., tx: 0., ty: 0. }).unwrap();
        assert!((value.shear - 0.5).abs() < 0.00001);
    }

    #[test]
    fn atlas_exact_lookup_and_validation() {
        let atlas = AtlasResolver::from_toml(
            r#"
            [[region]]
            id = "pea|IMAGE_PLANT_PEASHOOTER"
            texture = "atlases/pea.png"
            rect = [10, 20, 32, 64]
        "#,
        )
        .unwrap();
        assert_eq!(
            atlas.resolve("pea|IMAGE_PLANT_PEASHOOTER").unwrap().rect[2],
            32.0
        );
        assert!(atlas.resolve("pea").is_none());
        assert!(
            AtlasResolver::from_toml(
                r#"
          [[region]]
          id = "bad"
          texture = "../escape.png"
          rect = [0,0,12,12]
        "#
            )
            .is_err()
        );
    }
    #[test]
    fn duplicate_and_invalid_rect_rejected() {
        assert!(
            AtlasResolver::from_toml(
                r#"
          [[region]]
          id = "x"
          texture = "a.png"
          rect = [0,0,4,4]
          [[region]]
          id = "x"
          texture = "b.png"
          rect = [0,0,5,5]
        "#
            )
            .is_err()
        );
        assert!(
            AtlasResolver::from_toml(
                r#"
          [[region]]
          id = "x"
          texture = "a.png"
          rect = [0,0,-4,4]
        "#
            )
            .is_err()
        );
    }
    #[test]
    fn image_anchor_uses_pam_geometry_not_atlas_pixels() {
        let translated = Affine2 {
            tx: 10.,
            ty: 20.,
            ..Affine2::IDENTITY
        };
        let centered = image_center_transform(translated, [40., 20.]);
        assert_eq!((centered.tx, centered.ty), (30., 30.));
        // 90-degree clockwise in source coordinates: x'= -y, y'=x.
        let rotated = Affine2 {
            a: 0.,
            b: 1.,
            c: -1.,
            d: 0.,
            tx: 10.,
            ty: 20.,
        };
        let centered = image_center_transform(rotated, [40., 20.]);
        assert_eq!((centered.tx, centered.ty), (0., 40.));
        // A sheared matrix must transform the offset through its columns.
        let sheared = Affine2 {
            a: 1.,
            b: 0.,
            c: 0.5,
            d: 1.,
            tx: 0.,
            ty: 0.,
        };
        let centered = image_center_transform(sheared, [40., 20.]);
        assert_eq!((centered.tx, centered.ty), (25., 10.));
    }
    #[test]
    fn malformed_pam_size_is_rejected() {
        assert!(
            AtlasResolver::from_toml(
                r#"
            [[region]]
            id="x"
            texture="images/a.png"
            rect=[0,0,10,10]
            logical_size=[0,5]
        "#
            )
            .is_err()
        );
    }
    #[test]
    fn matching_draw_parts_are_interpolated() {
        let sprite = DrawSprite {
            resource_id: "x".into(),
            transform: Affine2::IDENTITY,
            color: [1.; 4],
            additive: false,
            layer_order: vec![0],
            sprite_path: vec![],
        };
        let mut next = sprite.clone();
        next.transform.tx = 100.;
        let frame = interpolate_draw_lists(&[sprite], &[next], 0.25);
        assert_eq!(frame[0].transform.tx, 25.);
    }
}

//! Draw Core PAM quads with egui; never advance the animation in the renderer.
use super::asset_browser::LoadedTexture;
use eframe::egui::{self, Color32, Pos2};
use pvz2_engine::{animation::DrawSprite, visual::{AtlasResolver, pam_affine_quad}};
use std::{collections::BTreeMap, path::{Path, PathBuf}};

/// Use original affine geometry and atlas UVs. The origin is in PAM coordinates,
/// scale converts PAM units to project world units. Core uses y-down coordinates.
pub fn draw(
    painter: &egui::Painter, parts: &[DrawSprite], atlas: &AtlasResolver,
    textures: &BTreeMap<PathBuf, LoadedTexture>, position: [f32; 2],
    scale: f32, origin: [f32; 2], screen: impl Fn(f32, f32) -> Pos2,
) -> Result<bool, String> {
    // Validate all visible parts before submitting any mesh (no half-rendered fallback).
    let mut meshes = Vec::new();
    for part in parts {
        if part.color[3] <= 0.0 { continue; }
        // Zero-scale layers are legitimate authored visibility transitions.
        let m = part.transform;
        let determinant = m.a * m.d - m.b * m.c;
        if determinant.is_finite() && determinant.abs() < 1e-9 { continue; }
        let region = atlas.resolve(&part.resource_id)
            .ok_or_else(|| format!("Unmapped PAM resource: {}", part.resource_id))?;
        let path = Path::new("assets").join(&region.texture);
        let texture = textures.get(&path)
            .ok_or_else(|| format!("Missing PAM texture: {}", path.display()))?;
        let [w, h] = texture.source_size;
        // Zero viewport and origin give local x/right, y/up coordinates. Convert
        // back to the preview's y-down world once, preserving shear/reflection.
        let quad = pam_affine_quad(part, region, [w as f32, h as f32], [0., 0.], [0., 0.])?;
        let color = part.color.map(|v| (v.clamp(0., 1.) * 255.).round() as u8);
        let tint = Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3]);
        let mut mesh = egui::Mesh::with_texture(texture.id());
        for i in 0..4 {
            let [x, y, _] = quad.positions[i];
            let [u, v] = quad.uv[i];
            mesh.vertices.push(egui::epaint::Vertex {
                pos: screen(position[0] + (x - origin[0]) * scale, position[1] + (-y - origin[1]) * scale),
                uv: Pos2::new(u, v), color: tint,
            });
        }
        // egui uses normal alpha blending; additive PAM layers are not special-cased.
        mesh.indices.extend_from_slice(&quad.indices);
        meshes.push(mesh);
    }
    let drawn = !meshes.is_empty();
    for mesh in meshes { painter.add(egui::Shape::mesh(mesh)); }
    Ok(drawn)
}

//! Shared runtime texture loader.
use eframe::egui::{self, TextureHandle};
use pvz2_engine::creator::assets;
use std::path::Path;
/// A GPU texture and the original image dimensions. PAM atlas rectangles refer
/// to source pixels, even when the uploaded image is smaller than the source.
pub struct LoadedTexture {
    handle: TextureHandle,
    pub source_size: [usize; 2],
}
impl std::ops::Deref for LoadedTexture {
    type Target = TextureHandle;
    fn deref(&self) -> &Self::Target { &self.handle }
}

/// Bound image dimensions before decoding and respect egui's active texture limit.
/// Keep the original file unchanged; only the uploaded pixels are resized.
pub fn load_texture(ctx: &egui::Context, root: &Path, path: &Path, thumbnail: bool) -> Result<LoadedTexture, String> {
    let file = assets::asset_file(root,path).map_err(|e|e.to_string())?;
    if file.metadata().map_err(|e|e.to_string())?.len() > 64*1024*1024 { return Err("Image exceeds 64 MiB".into()); }
    let reader = image::ImageReader::open(&file).map_err(|e|e.to_string())?.with_guessed_format().map_err(|e|e.to_string())?;
    let (w,h) = reader.into_dimensions().map_err(|e|e.to_string())?;
    if w==0 || h==0 || w>8192 || h>8192 || u64::from(w)*u64::from(h)>32_000_000 { return Err("Image dimensions exceed preview limit".into()); }
    let img = image::open(&file).map_err(|e|e.to_string())?;
    let limit = ctx.input(|i| i.max_texture_side).min(u32::MAX as usize) as u32;
    if limit == 0 { return Err("Graphics backend reported zero texture capacity".into()); }
    let limit = if thumbnail { limit.min(128) } else { limit };
    let rgba = if w > limit || h > limit {
        img.resize(limit, limit, image::imageops::FilterType::Triangle).into_rgba8()
    } else { img.into_rgba8() };
    let size = [rgba.width() as usize, rgba.height() as usize];
    let handle = ctx.load_texture(path.to_string_lossy(), egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()), egui::TextureOptions::LINEAR);
    Ok(LoadedTexture { handle, source_size: [w as usize, h as usize] })
}


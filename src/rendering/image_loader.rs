//! PNG loading that keeps transparency intact.
//!
//! We decode to straight RGBA8 and hand it to egui as unmultiplied alpha; egui
//! premultiplies on upload and blends on the GPU, so semi-transparent edges
//! stay smooth and nothing is flattened onto a background colour.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use egui::{ColorImage, Context as EguiContext, TextureHandle, TextureOptions};

/// Larger images are downscaled once on load to stay within GPU texture limits.
const MAX_SIDE: u32 = 2048;

pub fn load_color_image(path: &Path) -> Result<ColorImage> {
    let img = image::open(path).with_context(|| format!("couldn't open {}", path.display()))?;
    let mut rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w.max(h) > MAX_SIDE {
        let scale = MAX_SIDE as f32 / w.max(h) as f32;
        let (nw, nh) = (((w as f32 * scale) as u32).max(1), ((h as f32 * scale) as u32).max(1));
        rgba = image::imageops::resize(&rgba, nw, nh, image::imageops::FilterType::Lanczos3);
    }
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

enum Entry {
    Ready(TextureHandle),
    Failed(String),
}

/// Loads each file once and remembers the result (including failures, so a
/// missing file isn't re-read every frame).
#[derive(Default)]
pub struct TextureCache {
    map: HashMap<PathBuf, Entry>,
}

impl TextureCache {
    pub fn get(&mut self, ctx: &EguiContext, path: &Path) -> Result<TextureHandle, String> {
        if let Some(hit) = self.map.get(path) {
            return match hit {
                Entry::Ready(t) => Ok(t.clone()),
                Entry::Failed(e) => Err(e.clone()),
            };
        }
        let entry = self.map.entry(path.to_path_buf()).or_insert_with(|| {
            match load_color_image(path) {
                Ok(img) => Entry::Ready(ctx.load_texture(path.to_string_lossy(), img, TextureOptions::LINEAR)),
                Err(e) => {
                    tracing::warn!(path = %path.display(), error = %e, "image load failed");
                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    Entry::Failed(format!("Couldn't load \"{name}\". It may have been moved or deleted"))
                }
            }
        });
        match entry {
            Entry::Ready(t) => Ok(t.clone()),
            Entry::Failed(e) => Err(e.clone()),
        }
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }

    /// Forget a cached result so the next `get` re-reads the file.
    pub fn forget(&mut self, path: &Path) {
        self.map.remove(path);
    }
}

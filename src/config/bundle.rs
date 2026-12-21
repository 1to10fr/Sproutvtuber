//! Share a character as one `.rustyvtuber` file (a zip with `character.json` and its PNGs).
//!
//! Importing never trusts names inside the archive: entries are looked up by the
//! exact name listed in `character.json`, and every file we write goes to a path
//! we generate ourselves, so a hostile archive cannot write outside the library.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use anyhow::{Context, Result, bail};
use zip::write::SimpleFileOptions;

use super::paths;
use crate::avatar::character::{Character, new_id};
use crate::avatar::expression::Expression;
use crate::rendering::image_loader::load_color_image;

const MANIFEST: &str = "character.json";
const MAX_JSON: u64 = 1 << 20;
const MAX_IMAGE: u64 = 25 << 20;
const MAX_IMAGES: usize = 64;

fn safe_key(key: &str) -> String {
    let k: String = key.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').take(48).collect();
    if k.is_empty() { "image".into() } else { k }
}

fn key_is_known(c: &Character, key: &str) -> bool {
    if matches!(key, "idle_blink" | "talking_blink" | "talking_loud" | "talking_alt" | "sleeping") {
        return true;
    }
    match Expression::from_key(key) {
        Some(Expression::Custom(id)) => c.custom_expressions.iter().any(|x| x.id == id),
        Some(_) => true,
        None => false,
    }
}

/// Write `character` and its images to `dest`. Returns warnings (e.g. a missing image file).
pub fn export_character(app_dir: &Path, character: &Character, dest: &Path) -> Result<Vec<String>> {
    let mut warnings = Vec::new();
    let mut manifest = character.clone();
    manifest.expressions = BTreeMap::new();
    let file = File::create(dest).with_context(|| format!("couldn't create {}", dest.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (i, (key, rel)) in character.expressions.iter().enumerate() {
        let src = paths::resolve(app_dir, rel);
        let bytes = match std::fs::read(&src) {
            Ok(b) => b,
            Err(e) => {
                warnings.push(format!("Skipped {key}: {} ({e})", src.display()));
                continue;
            }
        };
        let name = format!("images/{i}-{}.png", safe_key(key));
        zip.start_file(name.as_str(), opts)?;
        zip.write_all(&bytes)?;
        manifest.expressions.insert(key.clone(), name);
    }
    zip.start_file(MANIFEST, opts)?;
    zip.write_all(serde_json::to_string_pretty(&manifest)?.as_bytes())?;
    zip.finish()?;
    Ok(warnings)
}

/// Read a bundle into the library as a brand-new character (new id, never replaces one).
/// The caller adds it to the settings. Returns the character and any warnings.
pub fn import_character(app_dir: &Path, src: &Path) -> Result<(Character, Vec<String>)> {
    let file = File::open(src).with_context(|| format!("couldn't open {}", src.display()))?;
    let mut zip = zip::ZipArchive::new(file).context("that isn't a Rustyvtuber character file")?;
    let mut json = Vec::new();
    zip.by_name(MANIFEST).context("character.json is missing")?.take(MAX_JSON + 1).read_to_end(&mut json)?;
    if json.len() as u64 > MAX_JSON {
        bail!("character.json is unreasonably large");
    }
    let mut ch: Character = serde_json::from_slice(&json).context("character.json couldn't be read")?;
    let listed = std::mem::take(&mut ch.expressions);
    if listed.len() > MAX_IMAGES {
        bail!("too many images in this file");
    }
    ch.custom_expressions.truncate(MAX_IMAGES);
    for c in &mut ch.custom_expressions {
        c.name = c.name.chars().take(60).collect();
    }
    ch.name = format!("{} (imported)", ch.name.chars().take(60).collect::<String>());
    ch.description = ch.description.chars().take(2000).collect();
    ch.id = new_id();
    ch.motion.bounce = ch.motion.bounce.clamp(0.0, 1.0);
    ch.motion.breathing = ch.motion.breathing.clamp(0.0, 1.0);
    ch.blink = ch.blink.clamped();
    ch.flair = ch.flair.clamped();

    let dir = app_dir.join("characters").join(&ch.id);
    let mut warnings = Vec::new();
    for (key, entry) in listed {
        if !key_is_known(&ch, &key) {
            warnings.push(format!("Ignored unknown expression \"{}\"", safe_key(&key)));
            continue;
        }
        let mut bytes = Vec::new();
        match zip.by_name(&entry) {
            Ok(f) => f.take(MAX_IMAGE + 1).read_to_end(&mut bytes)?,
            Err(_) => {
                warnings.push(format!("{} is listed but missing from the file", safe_key(&key)));
                continue;
            }
        };
        if bytes.len() as u64 > MAX_IMAGE {
            warnings.push(format!("{} is too large, skipped", safe_key(&key)));
            continue;
        }
        std::fs::create_dir_all(&dir).with_context(|| format!("couldn't create {}", dir.display()))?;
        let name = format!("{}-imported.png", safe_key(&key));
        let dest = dir.join(&name);
        std::fs::write(&dest, &bytes)?;
        if let Err(e) = load_color_image(&dest) {
            let _ = std::fs::remove_file(&dest); // our own just-written file
            warnings.push(format!("{} isn't a usable PNG, skipped ({e:#})", safe_key(&key)));
            continue;
        }
        ch.expressions.insert(key, format!("characters/{}/{name}", ch.id));
    }
    Ok((ch, warnings))
}

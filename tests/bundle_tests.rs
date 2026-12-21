use std::io::Write;

use rustyvtuber::avatar::character::Character;
use rustyvtuber::config::bundle::{export_character, import_character};

fn png() -> Vec<u8> {
    let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 120, 0, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rv-bundle-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn export_then_import_roundtrip() {
    let src = tmp("src");
    let dst = tmp("dst");
    let mut c = Character::new("Fox");
    std::fs::create_dir_all(src.join("characters/x")).unwrap();
    std::fs::write(src.join("characters/x/idle.png"), png()).unwrap();
    std::fs::write(src.join("characters/x/idle_blink.png"), png()).unwrap();
    c.set_image("idle", "characters/x/idle.png".into());
    c.set_image("idle_blink", "characters/x/idle_blink.png".into());
    c.set_image("talking", "characters/x/gone.png".into());
    let file = src.join("fox.rustyvtuber");
    let warnings = export_character(&src, &c, &file).unwrap();
    assert_eq!(warnings.len(), 1);

    let (got, w) = import_character(&dst, &file).unwrap();
    assert!(w.is_empty(), "{w:?}");
    assert_ne!(got.id, c.id);
    assert_eq!(got.name, "Fox (imported)");
    assert_eq!(got.expressions.len(), 2);
    for rel in got.expressions.values() {
        assert!(dst.join(rel).is_file());
    }
}

#[test]
fn rejects_garbage_and_skips_bad_or_hostile_entries() {
    let d = tmp("bad");
    let not_zip = d.join("a.rustyvtuber");
    std::fs::write(&not_zip, b"hello").unwrap();
    assert!(import_character(&d, &not_zip).is_err());

    let f = d.join("evil.rustyvtuber");
    let mut z = zip::ZipWriter::new(std::fs::File::create(&f).unwrap());
    let o = zip::write::SimpleFileOptions::default();
    z.start_file("character.json", o).unwrap();
    z.write_all(br#"{"name":"E","expressions":{"idle":"../../evil.png","talking":"images/t.png","../../x":"images/t.png"}}"#).unwrap();
    z.start_file("images/t.png", o).unwrap();
    z.write_all(b"not a png").unwrap();
    z.finish().unwrap();

    let (c, w) = import_character(&d, &f).unwrap();
    assert!(c.expressions.is_empty());
    assert_eq!(w.len(), 3, "{w:?}");
    assert!(!d.parent().unwrap().join("evil.png").exists());
}

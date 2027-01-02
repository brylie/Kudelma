//! Bake the artwork and Inter masks for the two desktop panel resolutions.
//! The CLAP file can travel on its own. No font or PNG decoder runs in the host.
use std::{
    env, fs,
    io::{BufWriter, Write},
    path::Path,
};
use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source},
    zeno::Format,
};

/// Keep the source artwork at its native 2x resolution.
fn artwork(out: &Path, name: &str) -> std::io::Result<()> {
    let source = format!("resources/{name}.png");
    println!("cargo:rerun-if-changed={source}");
    let file = std::io::BufReader::new(fs::File::open(source)?);
    let mut reader = png::Decoder::new(file).read_info()?;
    let mut rgb = vec![0; 1664 * 316 * 3];
    let frame = reader.next_frame(&mut rgb)?;
    assert_eq!((frame.width, frame.height), (1664, 316));
    assert_eq!(frame.color_type, png::ColorType::Rgb);
    assert_eq!(frame.bit_depth, png::BitDepth::Eight);
    fs::write(out.join(format!("{name}.rgb")), rgb)
}

/// Store the measured glyph positions separately from the packed alpha masks.
fn typeface(out: &Path) -> std::io::Result<()> {
    let path = "../kudelma-ui/fonts/inter/InterVariable.ttf";
    println!("cargo:rerun-if-changed={path}");
    let data = fs::read(path)?;
    let font = FontRef::from_index(&data, 0).expect("Inter font");
    let mut context = ScaleContext::new();
    let mut render = Render::new(&[Source::Outline]);
    render.format(Format::Alpha);
    let coords: Vec<_> = font.variations().normalized_coords([("wght", 550.)]).collect();
    let mut ink = Vec::new();
    let mut table = BufWriter::new(fs::File::create(out.join("glyphs.rs"))?);
    writeln!(table, "[")?;
    for density in [1., 2.] {
        for size in [10., 12., 14., 18., 40.] {
            let size = size * density;
            let mut scaler = context
                .builder(font)
                .size(size)
                .normalized_coords(coords.iter())
                .build();
            let metrics = font.glyph_metrics(&coords).scale(size);
            writeln!(table, "[")?;
            for symbol in (' '..='~').chain('\u{a0}'..='\u{17f}') {
                let id = font.charmap().map(symbol);
                let advance = metrics.advance_width(id);
                let image = render.render(&mut scaler, id).unwrap_or_default();
                let p = image.placement;
                writeln!(
                    table,
                    "Glyph({}, {}, {}, {}, {}, {advance:.4}),",
                    ink.len(),
                    p.left,
                    p.top,
                    p.width,
                    p.height
                )?;
                ink.extend(image.data);
            }
            writeln!(table, "],")?;
        }
    }
    writeln!(table, "]")?;
    table.flush()?;
    fs::write(out.join("ink.bin"), ink)
}

/// Ship the same ordered collection as the desktop patch library.
/// New files join on the next build. No paths or reads survive at runtime.
fn library(out: &Path) -> std::io::Result<()> {
    let dir = Path::new("../../patch-library/patches");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files = fs::read_dir(dir)?
        .map(|e| e.map(|f| f.path()))
        .collect::<Result<Vec<_>, _>>()?;
    files.sort();
    let mut table = BufWriter::new(fs::File::create(out.join("library.rs"))?);
    writeln!(table, "&[")?;
    for path in files.iter().filter(|p| p.extension().is_some_and(|x| x == "ron")) {
        writeln!(table, "{:?},", fs::read_to_string(path)?)?;
    }
    writeln!(table, "]")?;
    table.flush()
}

/// Only the desktop panel and its native Rust tests need these assets.
fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        return Ok(());
    }
    let dir = env::var_os("OUT_DIR").expect("Cargo output directory");
    let out = Path::new(&dir);
    if env::var_os("CARGO_FEATURE_PATCH_PLAYER").is_some() {
        library(out)?;
    } else {
        artwork(out, "grand")?;
        artwork(out, "upright")?;
    }
    typeface(out)
}

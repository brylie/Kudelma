//! Bake the two photographs and Inter glyphs into the Linux and Windows editors.
//! A single CLAP file can move between machines without a resource directory.
use std::io::{BufWriter, Cursor, Error, ErrorKind, Write};

use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source},
    zeno::Format,
};

/// Average each 2x2 square of the Retina artwork into one RGB pixel.
fn artwork(out: &mut impl Write, name: &str, data: &[u8]) -> std::io::Result<()> {
    let mut reader = png::Decoder::new(Cursor::new(data)).read_info()?;
    let mut rgb = vec![0; 1664 * 316 * 3];
    let frame = reader.next_frame(&mut rgb)?;
    assert_eq!((frame.width, frame.height), (1664, 316));
    assert_eq!(frame.color_type, png::ColorType::Rgb);
    assert_eq!(frame.bit_depth, png::BitDepth::Eight);
    writeln!(out, "constexpr unsigned {name}[] = {{")?;
    for pair in rgb.as_chunks::<{ 1664 * 6 }>().0 {
        let (top, bottom) = pair.split_at(1664 * 3);
        for x in (0..top.len()).step_by(6) {
            let channel = |i| {
                let sum = |row: &[u8]| u32::from(row[x + i]) + u32::from(row[x + i + 3]);
                (sum(top) + sum(bottom) + 2) / 4
            };
            write!(out, "0x{:02x}{:02x}{:02x},", channel(0), channel(1), channel(2))?;
            if (x + 6) % 96 == 0 {
                writeln!(out)?;
            }
        }
    }
    writeln!(out, "}};")
}

/// Keep just the printable English characters at the editor's five sizes.
fn typeface(out: &mut impl Write) -> std::io::Result<()> {
    let data = include_bytes!("../../kudelma-ui/fonts/inter/InterVariable.ttf");
    let font = FontRef::from_index(data, 0).expect("Inter font");
    let mut context = ScaleContext::new();
    let mut render = Render::new(&[Source::Outline]);
    render.format(Format::Alpha);
    let coords: Vec<_> = font.variations().normalized_coords([("wght", 550.)]).collect();
    let mut ink = Vec::new();
    writeln!(out, "struct Glyph {{ int offset, left, top, w, h; float advance; }};")?;
    writeln!(out, "constexpr Glyph glyphs[][95] = {{")?;
    for size in [10., 12., 14., 18., 40.] {
        let mut scaler = context
            .builder(font)
            .size(size)
            .normalized_coords(coords.iter())
            .build();
        let metrics = font.glyph_metrics(&coords).scale(size);
        writeln!(out, "{{")?;
        for byte in b' '..=b'~' {
            let id = font.charmap().map(char::from(byte));
            let advance = metrics.advance_width(id);
            let image = render.render(&mut scaler, id).unwrap_or_default();
            let p = image.placement;
            writeln!(
                out,
                "{{{}, {}, {}, {}, {}, {advance:.4}f}},",
                ink.len(),
                p.left,
                p.top,
                p.width,
                p.height
            )?;
            ink.extend(image.data);
        }
        writeln!(out, "}},")?;
    }
    writeln!(out, "}};\nconstexpr unsigned char ink[] = {{")?;
    for line in ink.chunks(32) {
        for alpha in line {
            write!(out, "{alpha},")?;
        }
        writeln!(out)?;
    }
    writeln!(out, "}};")
}

/// Generate one private C++ include. No font or PNG decoder runs in the host.
fn main() -> std::io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "usage: panel_assets OUTPUT_HEADER"))?;
    let mut out = BufWriter::new(std::fs::File::create(path)?);
    artwork(&mut out, "grandArt", include_bytes!("../resources/grand.png"))?;
    artwork(&mut out, "uprightArt", include_bytes!("../resources/upright.png"))?;
    typeface(&mut out)?;
    out.flush()
}

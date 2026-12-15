//! A drawing written as an SVG file.

use loom_picture::{BEHIND, Drawing};
use loom_style::{Icons, Style};
use loom_ui_core::Color;
use std::fmt::Write;

/// The fonts a name is drawn in: the app's own where the reader has it.
const FONTS: &str = "Inter, system-ui, sans-serif";

/// Writes `drawing` as an SVG file titled `title`, with `description` as
/// its text alternative. The same drawing always gives the same bytes.
pub fn svg(drawing: &Drawing, style: &Style, title: &str, description: &str) -> String {
    let mut out = String::new();
    // Writing to a `String` never fails.
    let _ = write(&mut out, drawing, style, title, description);
    out
}

/// Writes the parts in the order they are drawn.
fn write(out: &mut String, drawing: &Drawing, style: &Style, title: &str, description: &str) -> std::fmt::Result {
    let (width, height) = (drawing.size.width, drawing.size.height);
    writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width:.1}" height="{height:.1}" viewBox="0 0 {width:.1} {height:.1}" role="img" aria-labelledby="title description">"#
    )?;
    writeln!(out, r#"<title id="title">{}</title>"#, escape(title))?;
    writeln!(out, r#"<desc id="description">{}</desc>"#, escape(description))?;
    let surfaces = &style.surfaces;
    let map = &style.canvas.map;
    let edge = map.border;
    writeln!(
        out,
        r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" fill="{}" stroke="{}" stroke-width="{edge:.1}"/>"#,
        edge / 2.0,
        edge / 2.0,
        width - edge,
        height - edge,
        map.radius,
        hex(surfaces.canvas),
        hex(surfaces.tile_edge),
    )?;
    writeln!(out, r#"<g id="lines" fill="none">"#)?;
    for line in &drawing.lines {
        let [a, b, c, d] = line.points;
        write!(
            out,
            r#"<path d="M{:.1} {:.1}C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}" stroke="{}" stroke-width="{:.2}""#,
            a.x,
            a.y,
            b.x,
            b.y,
            c.x,
            c.y,
            d.x,
            d.y,
            hex(line.colour),
            line.width,
        )?;
        if let Some(dash) = line.dash {
            write!(out, r#" stroke-dasharray="{dash:.1}""#)?;
        }
        writeln!(out, "/>")?;
    }
    writeln!(out, "</g>")?;
    let mut shapes = String::new();
    writeln!(
        out,
        r#"<g fill="{}" stroke="{}" stroke-width="{:.1}">"#,
        hex(surfaces.tile),
        hex(surfaces.tile_edge),
        map.tile_edge
    )?;
    for tile in &drawing.tiles {
        let rect = tile.bounds;
        let shape = format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}"/>"#,
            rect.x, rect.y, rect.width, rect.height, map.radius,
        );
        writeln!(out, "<g><title>{}</title>{shape}</g>", escape(&tile.title))?;
        shapes += &shape;
    }
    writeln!(out, "</g>")?;
    // The lines again, faintly, inside the tiles only: a line that goes in
    // at one side of a tile and out at another is seen to pass behind it.
    writeln!(out, r#"<clipPath id="tiles">{shapes}</clipPath>"#)?;
    writeln!(
        out,
        r##"<g clip-path="url(#tiles)"><use href="#lines" opacity="{BEHIND}"/></g>"##
    )?;
    writeln!(
        out,
        r#"<g font-family="{FONTS}" font-size="{:.1}" fill="{}">"#,
        drawing.text_size,
        hex(surfaces.text)
    )?;
    for tile in &drawing.tiles {
        for (at, text) in &tile.lines {
            write!(out, r#"<text x="{:.1}" y="{:.1}">{}</text>"#, at.x, at.y, escape(text))?;
        }
        if let Some((rect, (stroke, fill))) = tile.icon {
            let scale = rect.width / Icons::GRID;
            let colour = hex(style.icons.colour);
            write!(
                out,
                r#"<g transform="translate({:.1} {:.1}) scale({scale:.4})">"#,
                rect.x, rect.y
            )?;
            if !stroke.is_empty() {
                let width = style.icons.stroke / scale;
                write!(
                    out,
                    r#"<path d="{stroke}" fill="none" stroke="{colour}" stroke-width="{width:.2}" stroke-linecap="round" stroke-linejoin="round"/>"#
                )?;
            }
            if !fill.is_empty() {
                write!(out, r#"<path d="{fill}" fill="{colour}" fill-rule="evenodd"/>"#)?;
            }
            write!(out, "</g>")?;
        }
        writeln!(out)?;
    }
    writeln!(out, "</g>\n</svg>")
}

/// A colour as SVG writes it. Every colour here is opaque.
fn hex(colour: Color) -> String {
    let part = |value: f32| (value * 255.0).round() as u8;
    format!("#{:02X}{:02X}{:02X}", part(colour.r), part(colour.g), part(colour.b))
}

/// Text made safe for XML, which has no way to write most control
/// characters: each becomes a space.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c if c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}') => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests;

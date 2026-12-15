//! How wide a text is, estimated with no font, and a label cut to fit. It
//! draws nothing, so the canvas and the patch picture cut a name alike.

/// A label cut to fit `width` world units at `size`, with "…" when it is
/// too long. Used for port labels and panel captions.
///
/// Widths are estimated per character, not measured, so drawing never waits
/// on text layout. Narrow letters such as "i" count for less, so a short
/// word such as "Division" is not cut where an average width would cut it.
pub fn fit_label(label: &str, width: f32, size: f32) -> std::borrow::Cow<'_, str> {
    if text_width(label, size) <= width {
        return std::borrow::Cow::Borrowed(label);
    }
    let room = width / size - glyph_width('…');
    let mut used = 0.0;
    let kept: String = label
        .chars()
        .take_while(|&c| {
            used += glyph_width(c);
            used <= room
        })
        .collect();
    std::borrow::Cow::Owned(format!("{kept}…"))
}

/// Estimated width of `text` at font size `size`, in the same units as
/// `size`. See [`fit_label`].
pub fn text_width(text: &str, size: f32) -> f32 {
    text.chars().map(glyph_width).sum::<f32>() * size
}

/// Rough width of a character in a proportional sans font, as a share of
/// the font size. A little generous, so a label that fits by this count
/// fits on screen.
fn glyph_width(c: char) -> f32 {
    match c {
        'i' | 'j' | 'l' | 't' | 'f' | 'r' | 'I' | '.' | ',' | ':' | ';' | '\'' | '!' | '|' | ' ' => 0.28,
        '…' | 'M' | 'W' => 1.0,
        'm' => 0.82,
        'w' => 0.72,
        c if c.is_uppercase() => 0.66,
        _ => 0.53,
    }
}

#[cfg(test)]
mod tests;

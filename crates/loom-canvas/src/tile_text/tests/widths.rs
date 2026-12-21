//! The width table that fits tile text, checked against the bundled
//! interface font, and written from it.

use loom_style::text::{MEASURED, text_width};
use loom_ui::paint::Typesetter;
use loom_ui_core::{TextStyle, Weight};

/// The size the font is measured at, large so a rounding is small.
const SIZE: f32 = 100.0;

/// The environment variable that writes the table from the font.
const UPDATE: &str = "LOOM_UPDATE_WIDTHS";

/// The width of `text` as the interface font draws it in tile text, at
/// [`SIZE`]: regular weight, with tabular figures on its digits.
fn drawn(typesetter: &mut Typesetter, text: &str) -> f32 {
    let style = TextStyle {
        size: SIZE,
        line_height: 1.0,
        weight: Weight::Regular,
    };
    typesetter.measure(text, style, None).width
}

/// The table's source: each measured character and its advance as a share
/// of the font size, rounded up to a thousandth, sorted by character.
fn table_source(typesetter: &mut Typesetter) -> String {
    let mut chars: Vec<char> = MEASURED.chars().collect();
    chars.sort_unstable();
    let rows: String = chars
        .iter()
        .map(|&c| {
            let share = (drawn(typesetter, &c.to_string()) / SIZE * 1000.0).ceil() / 1000.0;
            format!("    ({c:?}, {share:?}),\n")
        })
        .collect();
    format!(
        "//! The interface font's advance widths, as a share of the font size, for\n\
         //! the characters in [`super::MEASURED`], sorted by character. Written by\n\
         //! `LOOM_UPDATE_WIDTHS=1 cargo test -p loom-canvas the_width_table_matches_the_font`,\n\
         //! which measures the bundled font: do not edit it by hand.\n\
         \n\
         /// Each character and its advance, rounded up to a thousandth.\n\
         pub(super) const WIDTHS: &[(char, f32)] = &[\n{rows}];\n"
    )
}

/// The width table in loom-style is what the bundled font measures, so a
/// text that fits by the table fits on screen (panel-widgets.md, Number,
/// Size). With `LOOM_UPDATE_WIDTHS=1` the test writes the table instead.
#[test]
fn the_width_table_matches_the_font() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../loom-style/src/text/widths.rs");
    let want = table_source(&mut Typesetter::new());
    if std::env::var_os(UPDATE).is_some() {
        std::fs::write(path, &want).expect("the width table is written");
    }
    let have = std::fs::read_to_string(path).expect("the width table");
    assert!(
        have == want,
        "the width table is not the font's; run `{UPDATE}=1 cargo test -p loom-canvas the_width_table_matches_the_font`"
    );
}

/// Whole texts, kerned as the font draws them, are never wider than the
/// table says, so the sum of advances is a safe width.
#[test]
fn a_text_is_never_drawn_wider_than_its_table_width() {
    let mut typesetter = Typesetter::new();
    for text in [
        "\u{2212}10.00",
        "12 dB/oct",
        "120 BPM",
        "1.0 kHz",
        "Resonance",
        "AVAVA",
        "To Ty Wa",
        "10159",
    ] {
        let table = text_width(text, SIZE);
        let font = drawn(&mut typesetter, text);
        assert!(font <= table + 0.01, "{text}: drawn {font}, table {table}");
    }
}

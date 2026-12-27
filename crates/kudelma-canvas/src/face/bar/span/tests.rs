use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_style::DARK;
use kudelma_ui::paint::packed;

/// Phase Span's face, 13 by 4 units.
fn layout() -> FaceLayout {
    let grid = DARK.canvas.tile.grid;
    let view = FaceView {
        archetype: Archetype::Bar,
        width: 13,
        height: 4,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        bars_below: 0,
        name: String::new(),
    };
    FaceLayout::new(
        Rect::new(Point::new(0.0, 0.0), Size::new(13.0 * grid, 4.0 * grid)),
        &view,
    )
}

/// Bar `bar` of `of`, from 1, `fill` of the way through.
fn at(bar: u32, of: usize, fill: f32) -> BarLive {
    BarLive {
        bar,
        beat: bar as usize - 1,
        fill,
        running: true,
        count: of,
        ..BarLive::default()
    }
}

/// The live marks' boxes with this colour, by their left edge and width.
fn filled(bars: usize, live: &BarLive, colour: Color) -> Vec<[f32; 2]> {
    super::super::marks(&layout(), &BarPicture::span(bars), live, &DARK)
        .iter()
        .filter(|shape| shape.fill() == packed(colour))
        .map(|shape| [shape.rect()[0], shape.rect()[2]])
        .collect()
}

/// The still picture has a hollow box for each bar, and one with ticks past
/// 16 (module-faces.md, The bars of a span).
#[test]
fn each_bar_has_a_box_until_they_close_up() {
    let still = |bars| {
        let mut shapes = Vec::new();
        super::super::build(&layout(), &BarPicture::span(bars), &DARK, &mut shapes);
        shapes.len()
    };
    assert_eq!(still(1), 1);
    assert_eq!(still(16), 16);
    assert_eq!(still(17), 1 + 4);
    assert_eq!(still(64), 1 + 15);
}

/// A wide bar fills from the left up to a white line, and a narrow one turns
/// white whole. The bars before it are filled.
#[test]
fn the_bar_that_plays_is_white() {
    let (phase, now) = (DARK.roles.phase, DARK.faces.now);
    let wide = at(2, 4, 0.5);
    let boxes = cells(&layout(), &BarPicture::span(4), &DARK);
    assert!(boxes[0].width >= DARK.faces.bar.wide);
    let fills = filled(4, &wide, phase);
    assert_eq!(fills.len(), 2);
    assert!((fills[1][1] - boxes[1].width * 0.5).abs() < 0.01);
    assert_eq!(filled(4, &wide, now)[0][1], DARK.faces.bar.edge);
    let narrow = at(3, 8, 0.5);
    let boxes = cells(&layout(), &BarPicture::span(8), &DARK);
    assert!(boxes[0].width < DARK.faces.bar.wide);
    assert_eq!(filled(8, &narrow, phase).len(), 2);
    assert_eq!(filled(8, &narrow, now), [[boxes[2].x, boxes[2].width]]);
}

/// Nothing is white while the transport stands, at any number of bars, and
/// the bar it stands in is filled to its place.
#[test]
fn a_stopped_span_has_no_white() {
    for bars in [4, 8, 32] {
        let live = BarLive {
            running: false,
            ..at(2, bars, 0.5)
        };
        assert!(filled(bars, &live, DARK.faces.now).is_empty(), "{bars}");
        assert!(!filled(bars, &live, DARK.roles.phase).is_empty(), "{bars}");
    }
}

/// Waiting has no fill, and done has every box filled and an end mark, so
/// the three looks of Once differ in shape and not in colour alone.
#[test]
fn waiting_and_done_differ_in_shape() {
    let look = |span| {
        let live = BarLive { span, ..at(1, 4, 0.0) };
        super::super::marks(&layout(), &BarPicture::span(4), &live, &DARK)
    };
    assert!(look(SpanNow::Waits).is_empty());
    let done = look(SpanNow::Done);
    assert_eq!(done.len(), 5);
    let mark = done[4].rect();
    let area = layout().area;
    assert!(mark[0] > layout().plot.x + layout().plot.width);
    assert!(mark[0] + mark[2] < area.x + area.width);
    // Nothing plays any more, so nothing is white.
    for white in [DARK.faces.now, DARK.surfaces.text] {
        assert!(done.iter().all(|shape| shape.fill() != packed(white)));
    }
}

/// A long span that is over keeps a tick at every fourth bar inside it, so
/// its bars can still be counted.
#[test]
fn a_long_span_that_is_over_keeps_its_ticks() {
    let live = BarLive {
        span: SpanNow::Done,
        ..at(1, 32, 0.0)
    };
    let shapes = super::super::marks(&layout(), &BarPicture::span(32), &live, &DARK);
    let ticks = shapes.iter().filter(|shape| shape.fill() == packed(DARK.surfaces.slot));
    assert_eq!(ticks.count(), 7);
}

/// Past 16 bars the fill ends at the place in the whole span, inside it.
#[test]
fn closed_boxes_fill_to_the_place() {
    let live = at(17, 32, 0.0);
    let fill = filled(32, &live, DARK.roles.phase)[0];
    assert!((fill[1] - layout().plot.width * 0.5).abs() < 0.01);
    let past = filled(32, &at(40, 40, 0.5), DARK.roles.phase)[0];
    assert!(past[1] <= layout().plot.width + 0.01);
}

/// The handle ends the first box, and there is none past 16 bars.
#[test]
fn the_handle_ends_the_first_box() {
    let place = first_end(&layout(), 4, &DARK);
    let first = cells(&layout(), &BarPicture::span(4), &DARK)[0];
    let point = layout().at(place.x, place.y);
    assert!((point.x - first.x - first.width).abs() < 0.01);
    assert!(first_end(&layout(), 16, &DARK).shown);
    assert!(!first_end(&layout(), 17, &DARK).shown);
}

/// The words say the bar and what the span does.
#[test]
fn the_words_say_the_bar() {
    let live = at(3, 8, 0.2);
    assert_eq!(words(&live), "Bar 3 of 8");
    let say = |live: BarLive| words(&live);
    assert_eq!(say(BarLive { running: false, ..live }), "Stopped at bar 3 of 8");
    assert_eq!(
        say(BarLive {
            span: SpanNow::Waits,
            ..live
        }),
        "Waiting for Start"
    );
    assert_eq!(
        say(BarLive {
            span: SpanNow::Done,
            ..live
        }),
        "Done"
    );
}

/// A handle at rest is in the phase colour and never white, which says which
/// bar plays.
#[test]
fn a_quiet_handle_is_in_the_spans_colour() {
    let value = crate::FaceValue {
        picture: crate::FacePicture::Bar(BarPicture {
            span: true,
            ..BarPicture::default()
        }),
        ..Default::default()
    };
    assert_eq!(value.line_colour(&DARK), DARK.roles.phase);
}

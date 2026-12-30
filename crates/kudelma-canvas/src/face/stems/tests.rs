use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_style::DARK;
use kudelma_ui::paint::packed;

/// The Resonant Body's face, 16 by 5 units, with its row of readouts.
fn layout() -> FaceLayout {
    let grid = DARK.canvas.tile.grid;
    let view = FaceView {
        bars_below: 0,
        archetype: Archetype::Stems,
        width: 16,
        height: 5,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(
        Rect::new(Point::new(0.0, 0.0), Size::new(16.0 * grid, 5.0 * grid)),
        &view,
    )
}

/// `count` tones, evenly spread, each as loud as a strike makes it.
fn live(count: usize) -> StemsLive {
    let tone = |at: usize| StemTone {
        at: 0.1 + 0.8 * at as f32 / count as f32,
        strike: 1.0,
        now: 0.5,
        ring: 0.6,
    };
    StemsLive {
        tones: (0..count).map(tone).collect(),
    }
}

/// The shapes of `colour`, as their left, top, width, and height.
fn coloured(shapes: &[Shape], colour: Color) -> Vec<[f32; 4]> {
    let of = shapes.iter().filter(|shape| shape.fill() == packed(colour));
    of.map(|shape| shape.rect()).collect()
}

/// The stems and the bars each have about half of the plot, so a pixel of
/// either still says something.
#[test]
fn the_stems_and_the_bars_share_the_plot() {
    let layout = layout();
    let y = |share| layout.at(0.0, share).y;
    assert!(layout.fits);
    let (stems, bars) = (y(FOOT) - y(1.0), y(0.0) - y(HANG));
    assert!(stems >= 24.0, "the stems: {stems} px");
    assert!(bars >= 24.0, "the bars: {bars} px");
}

/// Up is how loud and down is how long: the bright stem is the part that
/// rings now, the faint one goes on from it to the strike's level, and the
/// bar hangs under the floor, as wide as the stem.
#[test]
fn a_tone_stands_on_the_floor_and_hangs_under_it() {
    let layout = layout();
    let shapes = marks(&layout, &live(1), &DARK);
    let audio = DARK.signal(SignalRole::Audio);
    let bright = coloured(&shapes, audio)[0];
    let faint = coloured(&shapes, audio.faded(DARK.faces.trace.faint_audio))[0];
    let bar = coloured(&shapes, DARK.surfaces.text_dim)[0];
    assert!(
        (faint[1] + faint[3] - bright[1]).abs() < 0.01,
        "the faint part ends at the bright"
    );
    assert!(
        (faint[1] - layout.plot.y).abs() < 0.01,
        "the loudest strike reaches the top"
    );
    let floor = layout.at(0.0, FLOOR).y;
    assert!(bright[1] + bright[3] < floor && bar[1] > floor);
    assert_eq!((bar[0], bar[2]), (bright[0], bright[2]));
}

/// A bar ends at its tone's ring time, lower for a longer one, the longest
/// at the plot's foot, and a tone that dies at once still has a bar.
#[test]
fn a_bar_ends_at_its_ring_time() {
    let layout = layout();
    let bar = |ring: f32| {
        let mut state = live(1);
        state.tones[0].ring = ring;
        coloured(&marks(&layout, &state, &DARK), DARK.surfaces.text_dim)[0]
    };
    let foot = |ring| bar(ring)[1] + bar(ring)[3];
    assert!(foot(0.2) < foot(0.6) && foot(0.6) < foot(1.0));
    assert!((foot(1.0) - layout.at(0.0, 0.0).y).abs() < 0.01);
    assert_eq!(bar(0.0)[3], DARK.faces.stems.bar_min);
}

/// Where two tones stand too close, the one a strike makes louder is drawn,
/// whatever rings now, with its own bar. Stems far apart all stay.
#[test]
fn close_tones_draw_the_louder() {
    let layout = layout();
    let tone = |at, strike, now, ring| StemTone { at, strike, now, ring };
    let state = StemsLive {
        tones: vec![
            tone(0.5, 0.4, 0.4, 0.9),
            tone(0.505, 0.8, 0.1, 0.3),
            tone(0.6, 0.2, 0.0, 0.2),
        ],
    };
    let kept: Vec<f32> = drawn(&layout, &state, &DARK)
        .iter()
        .map(|(_, tone)| tone.strike)
        .collect();
    assert_eq!(kept, [0.8, 0.2]);
}

/// A tone under the floor draws nothing, unless a sound at the input makes
/// it ring, and one louder than a strike stops at the top.
#[test]
fn the_level_axis_holds_every_tone() {
    let layout = layout();
    let mut state = live(1);
    (state.tones[0].strike, state.tones[0].now) = (0.0, 0.0);
    assert!(marks(&layout, &state, &DARK).is_empty());
    state.tones[0].now = 1.7;
    let [_, y, ..] = coloured(&marks(&layout, &state, &DARK), DARK.signal(SignalRole::Audio))[0];
    assert!((y - layout.plot.y).abs() < 0.01, "{y}");
}

/// Up to 16 tones have wide stems, and more have thin ones.
#[test]
fn many_tones_have_thin_stems() {
    let width = |count| marks(&layout(), &live(count), &DARK)[0].rect()[2];
    assert_eq!(width(16), DARK.faces.stems.wide);
    assert_eq!(width(17), DARK.faces.stems.thin);
}

/// The axis runs across the whole well inside its padding, and the longest
/// bar ends clear of the readout.
#[test]
fn the_plot_fills_the_well() {
    let layout = layout();
    let (plot, area) = (layout.plot, layout.area);
    assert_eq!(plot.x - area.x, WELL_PADDING);
    assert_eq!(area.x + area.width - plot.x - plot.width, WELL_PADDING);
    let row = layout.readouts.unwrap();
    assert!((row.y - plot.y - plot.height - WELL_PADDING).abs() < 0.01);
}

/// The Reduced step draws the floor alone, with no grid.
#[test]
fn the_reduced_step_keeps_the_floor() {
    let layout = layout();
    let count = |full| {
        let mut shapes = Vec::new();
        build(&layout, full, &DARK, &mut shapes);
        shapes.len()
    };
    assert_eq!((count(false), count(true)), (1, 1 + DECADES.len()));
}

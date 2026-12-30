//! Tests of the Scene list's layout and look (panel-widgets.md, Scene list).

use super::*;
use crate::scene::GRID;
use kudelma_style::DARK;

/// Where every list of these tests is drawn.
fn bounds() -> Rect {
    let (width, height) = SCENE_LIST_SIZE;
    Rect::new(
        Point::new(100.0, 40.0),
        Size::new(f32::from(width) * GRID, f32::from(height) * GRID),
    )
}

/// A list of `scenes` scenes and `lines` controls, each at 0.2 in scene A and
/// at 0.8 in scene B, with scene A there.
fn list(scenes: usize, lines: usize) -> SceneListValue {
    let mark = |scene, at| SceneMark { scene: Some(scene), at };
    let line = |n: usize| SceneLine {
        name: format!("Filter Control {n}"),
        control: format!("Control {n}"),
        tile: Some(7),
        track: SceneTrack::Travel {
            from: Some(mark(0, 0.2)),
            to: mark(1, 0.8),
        },
        curve: Some(0),
    };
    SceneListValue {
        still: Arc::new(SceneListStill {
            lines: (0..lines).map(line).collect(),
            names: (0..scenes).map(unnamed_scene).collect(),
            curves: SceneCurves::default(),
            there: 0,
            coming: None,
            adds: true,
            picking: false,
            on_surface: false,
        }),
        live: vec![SceneLive::default(); lines],
        ..SceneListValue::default()
    }
}

/// `value` with scene B on its way in a timed change.
fn coming(mut value: SceneListValue) -> SceneListValue {
    let still = Arc::make_mut(&mut value.still);
    (still.coming, still.adds) = (Some(1), false);
    value
}

/// How many shapes have `colour` as their fill.
fn filled(value: &SceneListValue, colour: Color) -> usize {
    shapes(bounds(), Some(value), &DARK)
        .iter()
        .filter(|shape| shape.fill() == kudelma_ui::paint::packed(colour))
        .count()
}

/// With any number of scenes, the parts stand inside the list, none covers
/// another, and Store and the words stay where they are.
#[test]
fn the_parts_never_overlap() {
    for scenes in 1..=MOST_SCENES {
        let value = list(scenes, 9);
        let parts = value.shown().map(ScenePart::Line).chain(value.row());
        let mut areas: Vec<Rect> = parts
            .map(|part| part_rect(bounds(), &value, part, &DARK).unwrap())
            .collect();
        areas.push(words_rect(bounds(), &DARK));
        let fixed = part_rect(bounds(), &list(1, 0), ScenePart::Store, &DARK);
        assert_eq!(part_rect(bounds(), &value, ScenePart::Store, &DARK), fixed);
        for (n, a) in areas.iter().enumerate() {
            assert!(a.x >= bounds().x && a.x + a.width <= bounds().x + bounds().width);
            assert!(a.y >= bounds().y && a.y + a.height <= bounds().y + bounds().height + 0.01);
            for b in &areas[n + 1..] {
                let apart = a.x + a.width <= b.x
                    || b.x + b.width <= a.x
                    || a.y + a.height <= b.y + 0.01
                    || b.y + b.height <= a.y + 0.01;
                assert!(apart, "{scenes} scenes: {a:?} and {b:?}");
            }
        }
    }
}

/// A press finds the part that is drawn there, after a scroll too.
#[test]
fn a_press_finds_the_part_that_shows() {
    let mut value = list(3, 9);
    value.first = 2;
    for part in value.shown().map(ScenePart::Line).chain(value.row()) {
        let area = part_rect(bounds(), &value, part, &DARK).unwrap();
        assert_eq!(part_at(bounds(), &value, area.center(), &DARK), Some(part));
    }
    assert_eq!(part_rect(bounds(), &value, ScenePart::Line(1), &DARK), None);
    assert_eq!(value.shown(), 2..7);
    value.first = 99;
    assert_eq!(value.shown(), 4..9, "the lines stop at the last one");
}

/// Eight scenes have no "+". While a scene comes, "+" and Store wait. A bar
/// that a hand holds between two scenes takes a "+" and no Store.
#[test]
fn what_cannot_be_pressed_is_dim() {
    assert!(!list(8, 0).row().contains(&ScenePart::Add));
    let value = list(2, 1);
    assert!(value.enabled(ScenePart::Add) && value.enabled(ScenePart::Store));
    let mut held = coming(value.clone());
    Arc::make_mut(&mut held.still).adds = true;
    assert!(held.enabled(ScenePart::Add) && !held.enabled(ScenePart::Store));
    let value = coming(value);
    assert!(!value.enabled(ScenePart::Add) && !value.enabled(ScenePart::Store));
    assert!(value.enabled(ScenePart::Letter(0)));
    assert!(!list(2, 0).enabled(ScenePart::Store), "there is nothing to store");
}

/// At rest only the letter is green. A change lights the part of the track
/// between the marks, and the ring.
#[test]
fn green_shows_what_is_there_and_what_moves() {
    let light = DARK.roles.light_on;
    assert_eq!(filled(&list(2, 1), light), 1);
    assert!(filled(&coming(list(2, 1)), light) > 2);
}

/// The orange dot stands only on the letter of a changed scene.
#[test]
fn a_changed_scene_has_one_dot() {
    let mut value = list(2, 1);
    assert_eq!(filled(&value, DARK.roles.value), 0);
    value.changed = true;
    assert_eq!(filled(&value, DARK.roles.value), 1);
}

/// A long name keeps the control's part, so two controls of one module
/// differ, and never leaves its room.
#[test]
fn a_long_name_keeps_the_control() {
    let line = |control: &str| SceneLine {
        name: format!("Multimode Filter {control}"),
        control: control.to_owned(),
        tile: None,
        track: SceneTrack::Missing,
        curve: None,
    };
    let size = DARK.type_scale.body;
    let room = 98.0;
    let cutoff = line_name(&line("Cutoff"), room, size);
    assert!(cutoff.starts_with('M') && cutoff.ends_with(" Cutoff"), "{cutoff}");
    assert_ne!(cutoff, line_name(&line("Resonance"), room, size));
    for control in ["Cutoff", "Resonance", "Key track amount of the filter"] {
        assert!(
            text_width(&line_name(&line(control), room, size), size) <= room,
            "{control}"
        );
    }
    assert_eq!(line_name(&line("Cutoff"), 1000.0, size), "Multimode Filter Cutoff");
    let second = SceneLine {
        name: "Multimode Filter 2 Cutoff".to_owned(),
        ..line("Cutoff")
    };
    let second = line_name(&second, room, size);
    assert!(second.ends_with("\u{2026} 2 Cutoff"), "{second}");
    assert!(text_width(&second, size) <= room, "{second}");
}

/// More than five controls have a bar that says how much shows. It is as long
/// as that share, and at the end when the lines are.
#[test]
fn a_bar_says_that_there_are_more_lines() {
    assert!(thumb_shape(bounds(), &list(2, SCENE_LINES), &DARK).is_none());
    let mut value = list(2, 10);
    let place = |value: &SceneListValue| thumb_shape(bounds(), value, &DARK).expect("a bar").rect();
    let (well, inset) = (well(bounds(), &DARK), DARK.chrome.scroll.inset);
    let (top, room) = (place(&value), well.height - 2.0 * inset);
    assert!((top[1] - well.y - inset).abs() < 0.01 && (top[3] - room / 2.0).abs() < 0.01);
    value.first = 5;
    let low = place(&value);
    assert!((low[1] + low[3] - (well.y + well.height - inset)).abs() < 0.01);
}

/// Long names of the two ends lose their ends, and the place never does. A
/// short name leaves its room to the other.
#[test]
fn the_place_between_two_scenes_is_never_cut() {
    let long = "The very quiet verse before the last chorus";
    let words = |ends: [&str; 2]| {
        let between = SceneBetween {
            place: "0.40".into(),
            ends: ends.map(String::from),
        };
        between.fitted(300.0, 13.0)
    };
    assert_eq!(words(["Quiet", "Loud"]), "0.40 from Quiet to Loud");
    let both = words([long, long]);
    assert!(
        both.starts_with("0.40 from The") && both.matches('\u{2026}').count() == 2,
        "{both}"
    );
    assert!(text_width(&both, 13.0) <= 300.0, "{both}");
    let one = words([long, "Loud"]);
    assert!(one.ends_with("\u{2026} to Loud"), "{one}");
    assert!(one.len() > both.len() / 2 + 8, "{one}");
}

/// The letter of a changed scene stands on the side of its mark that the dot is
/// not on, and between two close marks it stays outside.
#[test]
fn a_letter_makes_room_for_the_dot() {
    let room = Rect::new(Point::new(0.0, 0.0), Size::new(120.0, 28.0));
    let mark = |scene, at| SceneMark { scene: Some(scene), at };
    let left = |from, dot| {
        let letters = mark_letters(room, from, mark(1, 0.5), dot, &DARK);
        letters.last().expect("a letter").2
    };
    assert!(left(None, Some(0.6)), "the dot is right of the mark");
    assert!(!left(None, Some(0.4)));
    assert!(!left(None, Some(0.5)) && !left(None, None));
    assert!(left(Some(mark(0, 0.0)), Some(0.6)));
    assert!(!left(Some(mark(0, 0.4)), Some(0.6)), "no room between the marks");
}

/// The line of a missing module has no part of its own to keep. It is cut at
/// its end when it is too long, and has no space before the cut mark.
#[test]
fn a_missing_module_is_cut_at_its_end() {
    let line = SceneLine {
        name: "A module that this version does not have".to_owned(),
        control: String::new(),
        tile: None,
        track: SceneTrack::Missing,
        curve: None,
    };
    let size = DARK.type_scale.body;
    let cut = line_name(&line, 98.0, size);
    assert!(cut.starts_with("A mod") && cut.ends_with('\u{2026}'), "{cut}");
    assert!(text_width(&cut, size) <= 98.0, "{cut}");
    assert_eq!(line_name(&line, 1000.0, size), line.name);
}

/// Only a curve of a line's own has a box, so the difference does not rest on
/// colour. The icon's square is at least 24 px, stands clear of the track and
/// the value, and a press on it finds the icon and not the line.
#[test]
fn a_curve_of_its_own_has_a_box() {
    let boxes = |value: &SceneListValue| {
        let icon = part_rect(bounds(), value, ScenePart::Curve(1), &DARK).expect("the icon");
        let shapes = shapes(bounds(), Some(value), &DARK);
        let at = [icon.x, icon.y, icon.width, icon.height];
        shapes.iter().filter(|shape| shape.rect() == at).count()
    };
    let mut value = list(2, 3);
    assert_eq!(boxes(&value), 0, "it follows the Scene");
    Arc::make_mut(&mut value.still).lines[1].curve = Some(1);
    assert_eq!(boxes(&value), 1);
    let line = part_rect(bounds(), &value, ScenePart::Line(1), &DARK).expect("the line");
    let [_, track, icon, right] = line_rooms(line, &DARK);
    assert!(icon.width >= 24.0 && icon.height >= 24.0);
    assert!(track.x + track.width < icon.x && icon.x + icon.width < right.x);
    let found = |x: f32| part_at(bounds(), &value, Point::new(x, icon.center_y()), &DARK);
    assert_eq!(found(icon.center_x()), Some(ScenePart::Curve(1)));
    assert_eq!(found(track.center_x()), Some(ScenePart::Line(1)));
    Arc::make_mut(&mut value.still).lines[1].curve = None;
    assert_eq!(
        part_at(bounds(), &value, icon.center(), &DARK),
        Some(ScenePart::Line(1))
    );
}

/// `scenes` on a panel, where the list is only buttons with the names.
fn on_panel(scenes: usize) -> SceneListValue {
    let mut value = list(scenes, 0);
    Arc::make_mut(&mut value.still).on_surface = true;
    value
}

/// On a panel there are only the scenes, in an item of one size. Each button is
/// inside it and over the words, and none covers another. Up to four fill the
/// width in one row, and five to eight stand in two rows of four places.
#[test]
fn the_buttons_on_a_panel_fill_one_size() {
    let size = Size::new(25.0 * crate::GRID, 6.0 * crate::GRID);
    let rect = Rect::new(Point::new(30.0, 40.0), size);
    let words = words_rect(rect, &DARK);
    for scenes in 1..=MOST_SCENES {
        let value = on_panel(scenes);
        assert_eq!(value.row(), (0..scenes).map(ScenePart::Letter).collect::<Vec<_>>());
        let areas: Vec<Rect> = (value.row().into_iter())
            .map(|part| part_rect(rect, &value, part, &DARK).unwrap())
            .collect();
        for (n, a) in areas.iter().enumerate() {
            assert!(a.x >= rect.x && a.x + a.width <= rect.x + rect.width + 0.01, "{scenes}");
            assert!(a.y >= rect.y && a.y + a.height <= words.y + 0.01, "{scenes}");
            assert_eq!(part_at(rect, &value, a.center(), &DARK), Some(ScenePart::Letter(n)));
            for b in &areas[n + 1..] {
                let apart = a.x + a.width <= b.x || a.y + a.height <= b.y;
                assert!(apart, "{scenes} scenes: {a:?} and {b:?}");
            }
        }
        let rows = if scenes > PANEL_ROW { 2.0 } else { 1.0 };
        let gap = DARK.canvas.scene_list.letter_gap;
        let high = (rect.height - words.height - (rows - 1.0) * gap) / rows;
        assert!((areas[0].height - high).abs() < 0.01, "{scenes}");
    }
}

/// Up and Down go between the two rows. From a place with no scene under it,
/// Down goes to the last one.
#[test]
fn the_rows_on_a_panel_are_one_step_apart() {
    let six = on_panel(6);
    assert_eq!(six.across(1, true), Some(5));
    assert_eq!(six.across(3, true), Some(5), "the last one");
    assert_eq!(six.across(5, false), Some(1));
    assert_eq!((six.across(5, true), six.across(1, false)), (None, None));
    assert_eq!(on_panel(4).across(0, true), None, "one row");
    assert_eq!(list(6, 0).across(1, true), None, "the tile has one row");
}

use crate::drawing::wrap;
use crate::*;
use loom_core::EngineConfig;
use loom_patch::{Patch, PreparedPatch};
use loom_style::DARK;
use loom_style::text::text_width;
use loom_ui_core::{Point, Rect, Size};

/// A patch text, ready to draw.
fn prepared(text: &str) -> PreparedPatch {
    let patch = Patch::from_ron(text).unwrap();
    patch
        .prepare(loom_modules::registry(), EngineConfig::default(), None)
        .unwrap()
}

/// A library patch, ready to draw.
fn library(stem: &str) -> PreparedPatch {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../patch-library/patches");
    prepared(&std::fs::read_to_string(format!("{folder}/{stem}.ron")).unwrap())
}

/// The picture at the site's size, and its words.
fn picture(patch: &PreparedPatch) -> (Drawing, String) {
    let level = Level::new(patch);
    (Drawing::new(&level, &DARK, Fit::SITE), describe(&level))
}

/// A level of tiles named `names` in a row, joined by `cables`.
fn row(names: &[&str], cables: &[(u32, u32)]) -> Level {
    let tiles = names.iter().enumerate().map(|(at, name)| LevelTile {
        id: at as u32,
        name: (*name).to_string(),
        number: None,
        icon: Some("sources"),
        bounds: Rect::new(Point::new(at as f32 * 300.0, 0.0), Size::new(240.0, 160.0)),
        sub_patch: false,
    });
    let links = cables.iter().map(|&(from, to)| Link {
        from,
        to,
        kind: LinkKind::Cable { stereo: false },
        signal: loom_style::SignalRole::Audio,
    });
    Level {
        tiles: tiles.collect(),
        links: links.collect(),
    }
}

/// The description the specification gives for the feedback patch.
#[test]
fn the_words_follow_the_signal_and_say_what_feeds_back() {
    let names = ["MIDI Note", "Add", "Sine", "Amplifier", "Audio Out", "Scale"];
    let level = row(&names, &[(0, 1), (1, 2), (2, 5), (2, 3), (3, 4), (5, 1)]);
    assert_eq!(
        describe(&level),
        "6 modules. MIDI Note to Add to Sine to Amplifier to Audio Out. Sine feeds back to Add through Scale."
    );
}

/// A loop that nothing feeds, a module that feeds itself, and a module with
/// no cable are each said, and every pair once.
#[test]
fn the_words_cover_loops_and_loose_modules() {
    let level = row(&["A", "B", "C", "D"], &[(0, 1), (1, 0), (2, 2)]);
    assert_eq!(
        describe(&level),
        "4 modules. C feeds back to itself. A feeds back to itself through B. Not connected: D."
    );
    assert_eq!(describe(&row(&["A"], &[])), "1 module.");
    assert_eq!(describe(&Level::default()), "0 modules.");
}

/// A run that leads into a loop is said up to the loop, and the loop from
/// where it starts, whether the loop is longer than the way out or not, and
/// also when the run joins it past the tile it goes back to.
#[test]
fn a_loop_is_said_from_where_it_starts() {
    let words = |names: &[&str], cables: &[(u32, u32)]| describe(&row(names, cables));
    assert_eq!(
        words(
            &["Osc", "Mixer", "Filter", "Delay", "Out"],
            &[(0, 1), (1, 2), (2, 3), (3, 1), (1, 4)],
        ),
        "5 modules. Osc to Mixer. Mixer feeds back to itself through Filter and Delay. Mixer to Out."
    );
    assert_eq!(
        words(&["A", "B", "C"], &[(0, 1), (1, 2), (2, 1)]),
        "3 modules. A to B. B feeds back to itself through C."
    );
    // Z joins the loop at its second tile, so Z itself feeds nothing back.
    assert_eq!(
        words(&["Z", "T", "Y", "A"], &[(0, 2), (1, 2), (2, 1), (3, 1)]),
        "4 modules. Z to Y. Y feeds back to T. A to T to Y."
    );
}

/// No library patch has a loop said through the module it starts from or
/// the one it goes back to.
#[test]
fn no_loop_goes_through_its_own_ends() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../patch-library/patches");
    let mut loops = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let Some(stem) = path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|_| path.extension().is_some_and(|e| e == "ron"))
        else {
            continue;
        };
        let words = picture(&library(stem)).1;
        for sentence in words.split(". ").filter(|s| s.contains(" feeds back to ")) {
            loops += 1;
            let (start, rest) = sentence.split_once(" feeds back to ").unwrap();
            let Some((target, through)) = rest.split_once(" through ") else {
                continue;
            };
            let through: Vec<&str> = through
                .trim_end_matches('.')
                .split(", ")
                .flat_map(|s| s.split(" and "))
                .collect();
            assert!(
                !through.contains(&start) && !through.contains(&target),
                "{stem}: {sentence}"
            );
        }
    }
    assert!(loops > 0, "the library has patches with feedback");
}

/// Modulation is said after the cables, with what is switched off, and
/// sub-patches are counted apart.
#[test]
fn the_words_say_modulation_and_sub_patches() {
    let mut level = row(&["LFO", "Filter", "Delay", "Voice"], &[(1, 2)]);
    level.tiles[3].sub_patch = true;
    for (to, enabled) in [(1, true), (2, true), (3, false)] {
        level.links.push(Link {
            from: 0,
            to,
            kind: LinkKind::Modulation { enabled },
            signal: loom_style::SignalRole::Modulation,
        });
    }
    assert_eq!(
        describe(&level),
        "3 modules and 1 sub-patch. Filter to Delay. LFO modulates Filter and Delay. \
         LFO modulates Voice, but this is switched off."
    );
}

/// The picture fits the width it is given until its least scale, where it
/// gets wider instead, and a small patch is not made larger.
#[test]
fn the_scale_stays_between_its_limits() {
    let width = |tiles: usize| {
        let level = row(&vec!["Saw"; tiles], &[]);
        Drawing::new(&level, &DARK, Fit::SITE).size.width
    };
    assert_eq!(width(2), 540.0 + 32.0);
    assert!((width(6) - 928.0).abs() < 0.01, "{}", width(6));
    assert!(width(40) > 928.0);
}

/// Names are never under 11 px, at any scale, and larger where the picture
/// is.
#[test]
fn names_stay_readable() {
    let size = |tiles: usize| Drawing::new(&row(&vec!["Saw"; tiles], &[]), &DARK, Fit::SITE).text_size;
    assert_eq!(size(1), 13.0);
    assert_eq!(size(40), 11.0);
}

/// A name wraps at its spaces, is cut where it does not fit, and always
/// keeps its whole number.
#[test]
fn a_cut_name_keeps_its_number() {
    let size = 11.0;
    assert_eq!(wrap("Voice Assigner", None, 200.0, size, 3), ["Voice Assigner"]);
    assert_eq!(wrap("Voice Assigner", None, 60.0, size, 3), ["Voice", "Assigner"]);
    assert_eq!(wrap("Amplifier", Some(28), 55.0, size, 2), ["Amplifier", "28"]);
    for width in [42.0, 50.0] {
        let lines = wrap("Amplifier", Some(28), width, size, 1);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].starts_with('A') && lines[0].ends_with("… 28"), "{lines:?}");
        assert!(text_width(&lines[0], size) <= width, "{lines:?}");
    }
    assert_eq!(wrap("", Some(28), 5.0, size, 1), ["28"]);
    assert!(wrap("", None, 50.0, size, 3).is_empty());
}

/// A cable leaves the middle of the source's right edge and enters the
/// middle of the target's left edge; stereo is thicker, and modulation is
/// dashed while it is on and dotted while it is off.
#[test]
fn lines_show_direction_and_kind() {
    let mut level = row(&["Saw", "Delay"], &[(0, 1)]);
    let line = |level: &Level| Drawing::new(level, &DARK, Fit::SITE).lines.remove(0);
    let mono = line(&level);
    assert_eq!(
        (mono.points[0], mono.points[3]),
        (Point::new(256.0, 96.0), Point::new(316.0, 96.0))
    );
    assert_eq!(mono.dash, None);
    level.links[0].kind = LinkKind::Cable { stereo: true };
    assert!(line(&level).width > mono.width);
    level.links[0].kind = LinkKind::Modulation { enabled: true };
    let on = line(&level);
    level.links[0].kind = LinkKind::Modulation { enabled: false };
    let off = line(&level);
    assert!(on.dash > off.dash && off.dash.is_some(), "{on:?} {off:?}");
    assert_eq!(on.colour, DARK.roles.assignment);
}

/// A short tile still shows a name on two lines, with its number whole, when
/// the second one's letters stay inside it, and one line when they do not.
#[test]
fn a_short_tile_has_a_second_line() {
    let lines = |height: f32| {
        // At the least scale, where names are 11 px.
        let mut level = row(&["Voice Spread"; 40], &[]);
        level.tiles[0].number = Some(18);
        level.tiles[0].bounds = Rect::new(Point::ORIGIN, Size::new(180.0, height));
        let tile = Drawing::new(&level, &DARK, Fit::SITE).tiles.remove(0);
        tile.lines.into_iter().map(|(_, text)| text).collect::<Vec<_>>()
    };
    let two = lines(120.0);
    assert_eq!(two.len(), 2, "{two:?}");
    assert!(two[0] == "Voice" && two[1].ends_with("18"), "{two:?}");
    assert_eq!(lines(75.0).len(), 1);
}

/// A name over a line behind its tile keeps the contrast text needs
/// (WCAG 1.4.3), for every line colour.
#[test]
fn a_line_behind_a_name_leaves_it_readable() {
    use loom_style::SignalRole;
    let (tile, text) = (DARK.surfaces.tile, DARK.surfaces.text);
    let mix = |a: f32, b: f32| a * (1.0 - BEHIND) + b * BEHIND;
    let lines = SignalRole::ALL.map(|role| DARK.signal(role));
    for line in lines.into_iter().chain([DARK.roles.assignment]) {
        let under = loom_ui_core::Color::rgb(mix(tile.r, line.r), mix(tile.g, line.g), mix(tile.b, line.b));
        let contrast = loom_style::measure::contrast_ratio(text, under);
        assert!(contrast >= 4.5, "{line:?}: {contrast}");
    }
}

/// The icon is left out of a tile with room for its name only.
#[test]
fn the_icon_gives_way_to_the_name() {
    let mut level = row(&["Saw"], &[]);
    let tile = |level: &Level| Drawing::new(level, &DARK, Fit::SITE).tiles.remove(0);
    assert!(tile(&level).icon.is_some());
    level.tiles[0].bounds.height = 30.0;
    let small = tile(&level);
    assert!(small.icon.is_none());
    assert_eq!(small.lines.len(), 1);
}

/// A patch has the same words with saved positions and without, gives the
/// same picture each time, and is placed with no tile over another.
#[test]
fn a_picture_needs_no_positions_and_is_stable() {
    let patch = library("fm-feedback");
    let mut bare = library("fm-feedback");
    for module in &mut bare.patch.modules {
        module.position = None;
    }
    for patch in [&patch, &bare] {
        let (_, words) = picture(patch);
        assert!(words.contains("Sine feeds back to Add through Scale."), "{words}");
        assert_eq!(picture(patch), picture(patch));
    }
    assert_eq!(picture(&patch), picture(&library("fm-feedback")));
    let level = Level::new(&bare);
    for (at, tile) in level.tiles.iter().enumerate() {
        for other in &level.tiles[at + 1..] {
            let (a, b) = (tile.bounds, other.bounds);
            let apart = a.x + a.width <= b.x || b.x + b.width <= a.x || a.y + a.height <= b.y || b.y + b.height <= a.y;
            assert!(apart, "{} covers {}", tile.name, other.name);
        }
    }
}

/// A module this build does not have still has a tile, with its label and no
/// family's icon.
#[test]
fn an_unknown_module_has_a_tile() {
    let patch = prepared(
        r#"Patch(version: 1, modules: [
            (id: 1, kind: "other.thing@1", label: Some("Mine")),
            (id: 2, kind: "loom.io.audio-out@1"),
        ], cables: [(from: (1, "out"), to: (2, "in"))])"#,
    );
    let level = Level::new(&patch);
    assert_eq!(level.tiles[0].title(), "Mine");
    assert_eq!(level.tiles[0].icon, None);
    assert_eq!(level.links.len(), 1);
}

/// The crate depends on the patch, the style, and plain types, and on
/// nothing that draws, so the app, the command-line tool, and a web build
/// can all use it. `scripts/check-portable.sh` holds it to no files and no
/// clock.
#[test]
fn it_depends_on_no_drawing_code() {
    let manifest = include_str!("../Cargo.toml");
    let (_, rest) = manifest.split_once("\n[dependencies]\n").unwrap();
    let names: Vec<&str> = rest
        .lines()
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split(['.', ' ', '=']).next())
        .collect();
    assert_eq!(names, ["loom-core", "loom-patch", "loom-style", "loom-ui-core"]);
    assert_eq!(manifest.matches("dependencies").count(), 2, "no other dependency table");
}

//! The patch map of every library patch (canvas-accessibility.md, The map).

use kudelma_canvas::{CanvasInput, MapView};
use kudelma_style::DARK;
use kudelma_ui::paint::testing::{Painted, Recorder};
use kudelma_ui_core::{Point, Rect, Size};

/// In every library patch, modules that stand clear of each other keep
/// their order on the map, no two icons touch, and the icons are large
/// enough to tell apart (rules 27 and 28). Prints how many patches have
/// the full size.
#[test]
fn library_maps_keep_the_order_of_the_modules() {
    let folder = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../patch-library/patches");
    let mut patches: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".ron"))
        .collect();
    patches.sort();
    assert!(patches.len() > 40, "the library is read");
    let tokens = &DARK.canvas.map;
    let (mut full, mut smallest) = (0, f32::MAX);
    for patch in &patches {
        let app = crate::ui_test::open_app(patch);
        let map = &app.session.patch_map;
        let view = MapView {
            graph: &map.drawing,
            generation: map.generation,
            auto: false,
        };
        let canvas = Rect::new(Point::ORIGIN, Size::new(1280.0, 832.0));
        let mut recorder = Recorder::default();
        CanvasInput::default().paint(&app.canvas_model().overview(Some(view)), canvas, &mut recorder);
        let area = view
            .bounds(&app.session.scene, kudelma_canvas::Camera::default(), canvas)
            .expect("the map shows");
        let icons: Vec<Rect> = recorder
            .painted
            .iter()
            .filter_map(|piece| match piece {
                Painted::Icon(run) if run.clip == area => Some(run.rect),
                _ => None,
            })
            .collect();
        let tiles: Vec<Rect> = app
            .session
            .scene
            .modules()
            .iter()
            .filter(|tile| map.drawing.icons.contains_key(&tile.id))
            .map(kudelma_canvas::ModuleView::bounds)
            .collect();
        assert_eq!(icons.len(), tiles.len(), "{patch}: every module has its icon");
        for (at, (icon, tile)) in icons.iter().zip(&tiles).enumerate() {
            for (other, next) in icons.iter().zip(&tiles).skip(at + 1) {
                let far = other.center() - icon.center();
                assert!(far.x.abs().max(far.y.abs()) >= icon.width, "{patch}: two icons touch");
                let across =
                    (tile.x + tile.width <= next.x && far.x < 0.0) || (next.x + next.width <= tile.x && far.x > 0.0);
                let down =
                    (tile.y + tile.height <= next.y && far.y < 0.0) || (next.y + next.height <= tile.y && far.y > 0.0);
                assert!(!across && !down, "{patch}: {tile:?} and {next:?} change places");
            }
        }
        let side = icons.first().expect("an icon").width;
        full += u32::from(side == tokens.icon);
        if side < smallest {
            smallest = side;
            println!("{patch}: {side} px, {} modules", icons.len());
        }
    }
    println!(
        "{full} of {} patches at {} px, the smallest {smallest}",
        patches.len(),
        tokens.icon
    );
    assert!(smallest >= 12.0, "{smallest}");
}

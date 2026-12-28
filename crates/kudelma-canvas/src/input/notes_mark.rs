//! The pointer on the mark under a phrase picture, which opens its notes in
//! the editor (note-editor.md, Opening and closing).

use super::choice_click::ChoiceClick;
use super::{CanvasInput, CanvasModel, Interaction, Reaction};
use crate::scene::{Hit, WidgetViewKind};
use kudelma_ui_core::{Point, Rect, Vector};

impl CanvasModel<'_> {
    /// The square that takes a press of the mark of the face at `widget`,
    /// while it has one.
    pub(super) fn notes_mark_target(&self, module: u32, widget: usize) -> Option<Rect> {
        let tile = self.scene.module(module)?;
        let face = tile.panel.widgets.get(widget)?.face()?;
        face.notes_mark_target(tile.widget_bounds(widget)?, self.style)
    }

    /// The mark of tile `module` under `world`. It wins over the caption row
    /// it stands in, and the box of a control under that row wins over it.
    pub(super) fn notes_mark_at(&self, module: u32, world: Point) -> Option<Hit> {
        let widgets = &self.scene.module(module)?.panel.widgets;
        let widget = (0..widgets.len()).find(|&widget| {
            let target = self.notes_mark_target(module, widget);
            target.is_some_and(|target| target.contains(world))
        })?;
        let on_a_box = widgets.iter().enumerate().any(|(index, view)| {
            let boxed = matches!(
                view.kind,
                WidgetViewKind::Number { .. } | WidgetViewKind::Select { .. } | WidgetViewKind::Toggle { .. }
            );
            let bounds = self.scene.module(module).and_then(|tile| tile.widget_bounds(index));
            boxed
                && bounds.is_some_and(|rect| {
                    crate::controls::control_box(rect, view.kind.name_side(), self.style).contains(world)
                })
        });
        (!on_a_box).then_some(Hit::NotesMark { module, widget })
    }

    /// A press on the mark. It opens the notes on release, as a button does,
    /// and a drag from it moves the tile, as from a curve's mark.
    pub(super) fn press_notes_mark(
        &self,
        state: &mut CanvasInput,
        (module, widget): (u32, usize),
        screen: Point,
        out: &mut Reaction,
    ) {
        self.select_for_edit(module, out);
        state.focus.set(module, widget, false);
        let moving = Interaction::Moving {
            ids: vec![module],
            start: state.camera.to_world(screen),
            applied: Vector::ZERO,
            click: Some(ChoiceClick::OpenLarger(module, widget)),
        };
        self.begin(state, moving, out);
    }
}

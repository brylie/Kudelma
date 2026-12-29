//! Pick mode on the canvas (`docs/design/scene.md`, Picking on the canvas): a
//! press or a key puts a control into a Scene, or takes it out, and changes no
//! value.
//!
//! The app says which controls can be picked, because only it knows what each
//! widget moves. MIDI learn keeps the same promise that a touch is safe, so
//! both modes ask [`CanvasModel::touch_is_safe`].

use super::overlay::marks;
use super::*;
use kudelma_ui_core::Modifiers;

/// What Pick mode shows on the canvas. While the canvas has one, a press on a
/// control picks it, or lets it go, and no press changes a value.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PickView {
    /// The controls that can be picked, by module ID and widget index, wherever
    /// they show. True for one that the Scene holds.
    pub controls: BTreeMap<(u32, usize), bool>,
}

impl<'a> CanvasModel<'a> {
    /// Turns on Pick mode, with what it shows.
    pub fn pick(mut self, pick: Option<&'a PickView>) -> Self {
        self.pick = pick;
        self
    }
}

impl CanvasModel<'_> {
    /// True in the modes where touching a control does not change its value:
    /// MIDI learn and Pick.
    pub(crate) fn touch_is_safe(&self) -> bool {
        self.learn.is_some() || self.pick.is_some()
    }

    /// What a touch of a control tells the app in one of those modes.
    pub(super) fn touched(&self, module: u32, widget: usize) -> CanvasEvent {
        if self.pick.is_some() {
            CanvasEvent::Pick {
                module,
                widget: Some(widget),
            }
        } else {
            CanvasEvent::Learn { module, widget }
        }
    }

    /// True in Pick mode for a tile that shows a control which can be picked,
    /// so a press on its name picks them all.
    pub(super) fn picks_tile(&self, module: u32) -> bool {
        self.pick
            .is_some_and(|pick| pick.controls.range((module, 0)..=(module, usize::MAX)).next().is_some())
    }

    /// True for a widget that works as usual in Pick mode: a Scene list, where
    /// Pick itself is, and an app list, which binds no parameter.
    fn works_while_picking(&self, module: u32, widget: usize) -> bool {
        self.is_scene_list(module, widget)
            || matches!(
                self.widget_kind(module, widget),
                Some(WidgetViewKind::Select { app: Some(_), .. })
            )
    }

    /// Asks the app to pick `widget`. It also hears of a part that cannot be
    /// picked, such as a handle of a face, so that no press is silent.
    fn ask_to_pick(&self, module: u32, widget: usize, out: &mut Reaction) {
        self.emit(out, self.touched(module, widget));
    }

    /// Takes a press in Pick mode. True when nothing else may act on it: a press
    /// on any part that sets something, so no value changes.
    pub(super) fn press_to_pick(&self, state: &mut CanvasInput, hit: &Hit, out: &mut Reaction) -> bool {
        if self.pick.is_none() {
            return false;
        }
        let (module, widget) = match *hit {
            Hit::Widget { module, widget } if self.works_while_picking(module, widget) => return false,
            Hit::Widget { module, widget }
            | Hit::Handle { module, widget, .. }
            | Hit::NotesMark { module, widget }
            | Hit::Grid { module, widget, .. }
            | Hit::Key { module, widget, .. }
            | Hit::Curve { module, widget, .. } => (module, widget),
            _ => return false,
        };
        self.select_for_edit(module, out);
        state.focus.set(module, widget, false);
        self.ask_to_pick(module, widget, out);
        true
    }

    /// Takes a key in Pick mode: Enter or Space picks the control that has the
    /// keys, Escape goes to the app, which ends the mode, and no other key
    /// changes a value. `None` for a key that does what it always does, and
    /// `Some(false)` for one that the app must see.
    pub(super) fn pick_key(
        &self,
        state: &CanvasInput,
        key: &Key,
        modifiers: Modifiers,
        repeat: bool,
        out: &mut Reaction,
    ) -> Option<bool> {
        // An open list or field has the keys first, and Escape closes it.
        if self.pick.is_none() || state.focus.has_overlay() || modifiers.shortcut() || key.opens_menu(modifiers) {
            return None;
        }
        // At once, from wherever the keys are, and they stay there.
        if matches!(key, Key::Escape) {
            return Some(false);
        }
        let (module, widget) = state.focus.control()?;
        if self.works_while_picking(module, widget) {
            return None;
        }
        match key {
            Key::Enter | Key::Space => {
                if !repeat {
                    self.ask_to_pick(module, widget, out);
                }
                Some(true)
            }
            Key::Up
            | Key::Down
            | Key::Left
            | Key::Right
            | Key::Home
            | Key::End
            | Key::PageUp
            | Key::PageDown
            | Key::Delete
            | Key::Backspace => Some(true),
            _ => None,
        }
    }

    /// The marks of Pick mode on the controls in the world area `visible`: a
    /// dashed ring, as in MIDI learn, on each that can be picked, and a whole
    /// green one with a tick on each that the Scene holds. *Why a tick:* the
    /// difference does not rest on colour.
    pub(super) fn pick_marks(&self, state: &CanvasInput, visible: Rect, overlay: &mut Overlay) {
        let Some(pick) = self.pick else {
            return;
        };
        let focus = self.ringed_control(state);
        for (&(id, widget), &picked) in &pick.controls {
            let Some(module) = self
                .scene
                .module(id)
                .filter(|module| module.bounds().intersects(visible))
            else {
                continue;
            };
            let (Some(view), Some(rect)) = (module.panel.widgets.get(widget), module.widget_bounds(widget)) else {
                continue;
            };
            // An inert control, such as one of an empty slot, takes no press.
            if !view.is_control() {
                continue;
            }
            let on = picked.then_some(self.style.roles.light_on);
            let focused = focus == Some((id, widget));
            self.mode_mark((&view.kind, rect), focused, on, state.camera.zoom, overlay);
            if picked {
                let (ring, _) = crate::controls::focus_ring(&view.kind, rect, self.style);
                let corner = Point::new(ring.x + ring.width, ring.y);
                overlay.shapes.extend(self.tick(corner));
            }
        }
    }

    /// The disc with a tick at the corner of a picked control's ring.
    fn tick(&self, corner: Point) -> [Shape; 3] {
        let (style, look) = (self.style, &self.style.canvas.pick);
        let [across, down] = look.overlap;
        let centre = Point::new(corner.x - across, corner.y + down);
        let radius = look.disc / 2.0;
        let disc = Shape::new(
            Rect::new(
                Point::new(centre.x - radius, centre.y - radius),
                Size::new(look.disc, look.disc),
            ),
            radius,
            style.roles.light_on,
            style.surfaces.tile,
            look.disc_edge,
        );
        // The foot of the tick stands a little under the middle.
        let [short, long] = look.tick;
        let foot = Point::new(
            centre.x - (long - short) / 2.0,
            centre.y + short / 2.0 + look.tick_width / 2.0,
        );
        let stroke = |across: f32| {
            let end = Point::new(foot.x + across, foot.y - across.abs());
            marks::stroke(foot, end, look.tick_width, style.surfaces.canvas)
        };
        [disc, stroke(-short), stroke(long)]
    }
}

#[cfg(test)]
mod tests;

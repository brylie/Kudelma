//! What the pointer or the keyboard is on: the one handle or point that is
//! in the value colour, and the pictures whose handles show (module-faces.md,
//! The look of a handle).

use crate::PanelValues;
use crate::face::handle;
use crate::face::phase_ring::RingLive;
use crate::face::{FaceLayout, FaceValue, FaceView, Grip};
use crate::input::curve_input::{CurveDrag, CurvePart};
use crate::input::focus::FaceFocus;
use crate::input::{CanvasInput, CanvasModel, Detail, Interaction};
use crate::scene::WidgetViewKind;
use crate::scene::{Hit, ModuleView};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::Vector;

/// The handle of the face `at` that the pointer is over, or holds in a
/// drag. While it drags one thing, nothing else is lit.
fn under_pointer(state: &CanvasInput, at: (u32, usize)) -> Option<usize> {
    let (face, handle) = match (&state.interaction, state.hover) {
        (
            &Interaction::Handle {
                module, widget, handle, ..
            },
            _,
        )
        | (&Interaction::Idle, Some(Hit::Handle { module, widget, handle })) => ((module, widget), handle),
        _ => return None,
    };
    (face == at).then_some(handle)
}

/// The curve and its point that the pointer is over, or holds.
fn point(state: &CanvasInput) -> Option<(u32, usize, usize)> {
    match (&state.interaction, state.hover) {
        (
            &Interaction::Curve {
                module,
                widget,
                drag: CurveDrag::Point { point, .. },
                ..
            },
            _,
        ) => Some((module, widget, point)),
        (
            &Interaction::Idle,
            Some(Hit::Curve {
                module,
                widget,
                part: CurvePart::Point(point),
                ..
            }),
        ) => Some((module, widget, point)),
        _ => None,
    }
}

impl CanvasModel<'_> {
    /// The ring marks drawn now: those the frame budget or reduced motion
    /// holds, or else the newest.
    pub(super) fn ring_shown<'a>(
        state: &'a CanvasInput,
        values: &'a PanelValues,
        (module, widget): (u32, usize),
    ) -> Option<&'a RingLive> {
        let held = state.faces.ring((module, widget));
        held.or_else(|| values.ring_live(module, widget))
    }

    /// The picture with handles, a face's or a curve's, that the pointer is
    /// in, a control inside it too, so the handles do not flicker as the pointer
    /// crosses one. None during a gesture, so a tile or a cable dragged across shows no
    /// handles; a press that has moved nothing yet is not one.
    pub(in crate::input) fn pointed_picture(&self, state: &CanvasInput) -> Option<(u32, usize)> {
        let resting = match &state.interaction {
            Interaction::Idle => true,
            Interaction::Moving { applied, .. } => *applied == Vector::ZERO,
            _ => false,
        };
        let world = state.cursor.filter(|_| resting)?;
        let module = match state.hover? {
            Hit::Module(module)
            | Hit::Handle { module, .. }
            | Hit::NotesMark { module, .. }
            | Hit::Curve { module, .. }
            | Hit::Widget { module, .. } => module,
            _ => return None,
        };
        let step = self.steps(state).of(module);
        let tile = self.scene.module(module)?;
        let widgets = tile.panel.widgets.iter().enumerate();
        let mut shown = widgets.filter(|(_, view)| !view.hidden && step.has_parts());
        shown
            .find(|&(widget, view)| match &view.kind {
                WidgetViewKind::Curve(_) => self
                    .curve_parts(module, widget)
                    .is_some_and(|(_, layout, _)| layout.plot().contains(world)),
                _ => self.face_parts(module, widget).is_some_and(|(_, layout, value)| {
                    step == Detail::Full
                        && layout.fits
                        && value.handles.iter().any(|place| place.shown)
                        && layout.area.contains(world)
                }),
            })
            .map(|(widget, _)| (module, widget))
    }

    /// Whether the picture `at` shows its handles now: the pointer is in it or
    /// drags a part of it, or the keyboard is in it (module-faces.md, The look
    /// of a handle).
    pub(in crate::input) fn shows_points(&self, state: &CanvasInput, at: (u32, usize)) -> bool {
        let dragged = match state.interaction {
            Interaction::Handle { module, widget, .. } | Interaction::Curve { module, widget, .. } => {
                (module, widget) == at
            }
            _ => false,
        };
        dragged
            || under_pointer(state, at).is_some()
            || self.keyed(state, at)
            || self.pointed_picture(state) == Some(at)
    }

    /// The white mark of the face `at` while its filter sings (module-faces.md,
    /// Where a filter starts to sing).
    pub(in crate::input) fn singing_mark(
        &self,
        at: (u32, usize),
        (face, layout, value): (&FaceView, &FaceLayout, &FaceValue),
        full: bool,
    ) -> Vec<Shape> {
        let Some(values) = self.values.filter(|values| values.is_singing(at.0, at.1)) else {
            return Vec::new();
        };
        let live = values
            .live_curves(at.0, at.1)
            .first()
            .map(|curve| curve.points.as_slice());
        let drawn = FaceLayout::drawn(layout.area, face, full, false);
        crate::face::sings::mark(&drawn, value, live, self.style)
    }

    /// Whether the picture `at` has the keyboard focus, and shows it: with its
    /// ring, or with the mark on a curve's chosen part, which a press leaves
    /// there too.
    fn keyed(&self, state: &CanvasInput, at: (u32, usize)) -> bool {
        let chosen = state.focus.curve_part().and_then(|_| state.focus.control());
        [state.focus.tab_control(), chosen].contains(&Some(at)) && self.selection.contains(&at.0)
    }

    /// The one handle of the face `at` that is lit: the one the pointer is
    /// over or holds, or else the one the keys move. A face with one handle
    /// has no inside, so its keys move that one.
    pub(super) fn lit_handle(&self, state: &CanvasInput, at: (u32, usize), value: &FaceValue) -> Option<usize> {
        under_pointer(state, at).or_else(|| {
            let picked = state.focus.face_handle().map(|face| face.handle);
            let mut shown = (0..value.handles.len()).filter(|&handle| self.handle_shown(at.0, at.1, handle));
            let only = shown.next().filter(|_| shown.next().is_none());
            picked.or(only).filter(|_| self.keyed(state, at))
        })
    }

    /// The controls of `module` that the lit part of a line, or the lit
    /// reticle, moves: their values are in the value colour with it, so the eye
    /// finds the number (module-faces.md, The look of a handle). None for a
    /// dot, whose values the face reads out.
    pub(in crate::input) fn lit_controls(&self, state: &CanvasInput, module: &ModuleView) -> Vec<usize> {
        let widgets = module.panel.widgets.iter().enumerate();
        let faces = widgets.filter(|(_, view)| view.face().is_some_and(|face| !face.handles.is_empty()));
        faces
            .filter_map(|(widget, _)| {
                let (_, layout, value) = self.face_parts(module.id, widget)?;
                let handle = self.lit_handle(state, (module.id, widget), value)?;
                let grip = Grip::of(&layout, value, handle)?;
                (!matches!(grip, Grip::Dot(_))).then(|| self.handle_twins(module.id, widget, handle))
            })
            .flatten()
            .collect()
    }

    /// The boxes of the controls that [`CanvasModel::lit_controls`] gives, one
    /// step lighter than the well they stand in. A knob has no box.
    pub(super) fn lit_boxes(&self, state: &CanvasInput, module: &ModuleView) -> Vec<Shape> {
        let lit = self.lit_controls(state, module).into_iter();
        lit.filter_map(|index| {
            let (view, rect) = (module.panel.widgets.get(index)?, module.widget_bounds(index)?);
            let value = self.values.and_then(|values| values.get(module.id, index));
            Some(crate::controls::lit_symbol(&view.kind, rect, value, self.style))
        })
        .flatten()
        .collect()
    }

    /// What the keys are on in the face `at`: the handle they chose, or the one
    /// reticle of a map, which the arrows move at once. `None` for the face
    /// itself.
    pub(super) fn keyed_handle(
        &self,
        state: &CanvasInput,
        layout: &FaceLayout,
        value: &FaceValue,
    ) -> Option<FaceFocus> {
        let reticle = || {
            let grip = Grip::of(layout, value, 0).filter(|_| value.handles.len() == 1)?;
            grip.is_always_shown().then_some(FaceFocus { handle: 0, grab: false })
        };
        state.focus.face_handle().or_else(reticle)
    }

    /// The handles of the face `at`: those that always show, and while a player
    /// is in its picture the others too. The lit one is over the rest, in the
    /// value colour, and a dot has its glow while the pointer can take it or
    /// holds it. A part of a line that the keys chose has its focus ring under
    /// it.
    pub(super) fn face_handles(
        &self,
        state: &CanvasInput,
        at: (u32, usize),
        (layout, value): (&FaceLayout, &FaceValue),
    ) -> Vec<Shape> {
        let (entered, px) = (self.shows_points(state, at), 1.0 / state.camera.zoom);
        let lit = self.lit_handle(state, at, value);
        let mut grips: Vec<(usize, Grip)> = (0..value.handles.len())
            .filter(|&index| self.handle_shown(at.0, at.1, index))
            .filter_map(|index| Some((index, Grip::of(layout, value, index)?)))
            .filter(|(_, grip)| entered || grip.is_always_shown())
            .collect();
        grips.sort_by_key(|&(index, _)| Some(index) == lit);
        let mut shapes = Vec::new();
        for (index, grip) in &grips {
            let is_lit = Some(*index) == lit;
            let picked = state.focus.face_handle().filter(|face| face.handle == *index);
            let ringed = picked.filter(|_| state.focus.tab_control() == Some(at) && self.selection.contains(&at.0));
            if let (Some(face), None) = (ringed, grip.outline(self.style)) {
                let width = self.style.chrome.focus.width * px;
                shapes.extend(grip.ringed(if face.grab { width * 2.0 } else { width }, self.style));
            }
            // The chosen part keeps its colour in its ring, though the pointer
            // is on another.
            let is_lit = is_lit || (ringed.is_some() && grip.outline(self.style).is_none());
            shapes.extend(handle::marks(layout, value, (*index, grip), is_lit, (px, self.style)));
            if under_pointer(state, at) == Some(*index) {
                shapes.extend(grip.glow(self.style));
            }
        }
        shapes
    }

    /// The points of the curve the pointer or the keyboard is in, in the
    /// line's colour, and the one it is on in the value
    /// colour with a glow. The larger
    /// view's picture has its points at rest, so here only the lit one is
    /// drawn. A pinned end is no point: it does not move.
    pub(super) fn curve_points_marks(&self, state: &CanvasInput) -> Vec<Shape> {
        let held = match &state.interaction {
            &Interaction::Curve { module, widget, .. } => Some((module, widget)),
            _ => None,
        };
        let tabbed = state.focus.control().filter(|&at| self.keyed(state, at));
        let mut pictures: Vec<_> = [held, self.pointed_picture(state), tabbed]
            .into_iter()
            .flatten()
            .collect();
        pictures.dedup();
        let mut shapes = Vec::new();
        for at in pictures {
            let Some((view, layout, data)) = self.curve_parts(at.0, at.1) else {
                continue;
            };
            if !layout.shows_points(data, self.style) {
                continue;
            }
            let picked = state.focus.curve_part().map(|focus| focus.part);
            let keyed = match picked.filter(|_| self.keyed(state, at)) {
                Some(CurvePart::Point(point)) => Some(point),
                _ => None,
            };
            let lit = point(state)
                .filter(|&(module, widget, _)| (module, widget) == at)
                .map(|(.., point)| point)
                .or(keyed);
            let mark = |point: usize, lit: bool| {
                let centre = data.points.get(point).map(|&at| layout.to_world(at));
                centre.map_or_else(Vec::new, |centre| view.point_mark(data, point, centre, lit, self.style))
            };
            let still = (0..data.points.len()).filter(|&point| !view.quarters && Some(point) != lit);
            shapes.extend(still.flat_map(|point| mark(point, false)));
            shapes.extend(lit.into_iter().flat_map(|point| mark(point, true)));
            if let Some(&centre) = lit
                .filter(|&point| !data.is_pinned(point))
                .and_then(|point| data.points.get(point))
            {
                let smooth = lit.is_some_and(|point| data.is_smooth(point));
                let outline = crate::curve_view::point_outline(layout.to_world(centre), smooth, self.style);
                shapes.push(outline.glow(self.style));
            }
        }
        shapes
    }
}

#[cfg(test)]
mod tests;

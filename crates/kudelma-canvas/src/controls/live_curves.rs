//! The curves and marks a response curve draws at the values in use now
//! (module-faces.md, The live curve), as the app works them out.

use super::{NEXT_GENERATION, Ordering, PanelValues};

/// A live curve, as places on its graph.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LiveLine {
    /// Its line, left to right, as [`crate::FaceCurve::points`] is.
    pub points: Vec<[f32; 2]>,
    /// Its fill where its teeth crowd, as [`crate::FaceCurve::columns`] is.
    pub columns: Vec<[f32; 4]>,
}

impl PanelValues {
    /// Sets a response curve's live curves, as a live value: one line per
    /// output that has moved, none while nothing has. The generation moves
    /// only if the lines did.
    pub fn set_live_curves(&mut self, module: u32, widget: usize, curves: &[LiveLine]) {
        if self.live_curves(module, widget) == curves {
            return;
        }
        self.live_curves.insert((module, widget), curves.to_vec());
        self.generation = NEXT_GENERATION.fetch_add(1, Ordering::Relaxed);
        self.live = self.generation;
    }

    /// Sets a response curve's live marks, as a live value: a place from 0 to
    /// 1 for each frequency that has moved. The generation moves only if the
    /// marks did.
    pub fn set_live_marks(&mut self, module: u32, widget: usize, marks: &[f32]) {
        if self.live_marks(module, widget) == marks {
            return;
        }
        self.live_marks.insert((module, widget), marks.to_vec());
        self.generation = NEXT_GENERATION.fetch_add(1, Ordering::Relaxed);
        self.live = self.generation;
    }

    /// A response curve's live marks, empty while nothing moves it.
    pub fn live_marks(&self, module: u32, widget: usize) -> &[f32] {
        self.live_marks.get(&(module, widget)).map_or(&[], Vec::as_slice)
    }

    /// A response curve's live curves, empty while nothing moves it.
    pub fn live_curves(&self, module: u32, widget: usize) -> &[LiveLine] {
        self.live_curves.get(&(module, widget)).map_or(&[], Vec::as_slice)
    }

    /// Sets where a sweep is, as a live value; `None` while nothing is read,
    /// or motion is reduced, so it is drawn at its start. The generation moves
    /// only if the lines did.
    pub fn set_moving_lines(&mut self, module: u32, widget: usize, now: Option<crate::MovingLines>) {
        if self.moving_lines(module, widget) == now.as_ref() {
            return;
        }
        match now {
            Some(now) => self.moving_lines.insert((module, widget), now),
            None => self.moving_lines.remove(&(module, widget)),
        };
        self.generation = NEXT_GENERATION.fetch_add(1, Ordering::Relaxed);
        self.live = self.generation;
    }

    /// Where a sweep is now, if its module has been read.
    pub fn moving_lines(&self, module: u32, widget: usize) -> Option<&crate::MovingLines> {
        self.moving_lines.get(&(module, widget))
    }

    /// Sets whether a filter sings now, as a live value. The generation moves
    /// only if it changed.
    pub fn set_singing(&mut self, module: u32, widget: usize, sings: bool) {
        let changed = if sings {
            self.singing.insert((module, widget))
        } else {
            self.singing.remove(&(module, widget))
        };
        if changed {
            self.generation = NEXT_GENERATION.fetch_add(1, Ordering::Relaxed);
            self.live = self.generation;
        }
    }

    /// Whether a filter sings now.
    pub fn is_singing(&self, module: u32, widget: usize) -> bool {
        self.singing.contains(&(module, widget))
    }

    /// The words of readout `index` of the face `value` of `(module, widget)`
    /// now: its number, or that the filter sings, while it does. The readout
    /// and the handle's hover text both say them, so they agree.
    pub(crate) fn readout_now<'a>(
        &self,
        (module, widget): (u32, usize),
        value: &'a crate::face::FaceValue,
        index: usize,
    ) -> Option<&'a str> {
        let (_, number) = value.readouts.get(index)?;
        let singing = value.singing.as_ref().filter(|(at, _)| *at == index);
        let singing = singing.filter(|_| self.is_singing(module, widget));
        Some(singing.map_or(number, |(_, words)| words))
    }
}

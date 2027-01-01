//! Moving tiles by a drag or by the arrow keys, so that none is left on
//! another (free-places.md). A drag follows the pointer over other tiles,
//! and lands on a free place when it ends.

use super::*;
use crate::free_place::{free_move, next_free};

/// The tiles of a drag, as they stood when it first moved, and where they
/// would land now. The scene the canvas is given is a step behind the
/// moves it reports, so a landing is worked out from the start.
#[derive(Debug, Clone)]
pub(super) struct TileDrag {
    tiles: Vec<Rect>,
    others: Vec<Rect>,
    /// How far from the start the tiles land, when the place they are over
    /// is not free. Worked out once for each grid step of the drag.
    landing: Option<Vector>,
}

/// The bounds of `tiles`.
fn bounds(tiles: Vec<&crate::ModuleView>) -> Vec<Rect> {
    tiles.into_iter().map(|tile| tile.bounds()).collect()
}

impl TileDrag {
    /// The tiles `ids` of `scene`, and all the others.
    fn new(scene: &Scene, ids: &[u32]) -> Self {
        let (tiles, others): (Vec<_>, Vec<_>) = scene.modules().iter().partition(|tile| ids.contains(&tile.id));
        Self {
            tiles: bounds(tiles),
            others: bounds(others),
            landing: None,
        }
    }

    /// The tiles moved by `by` from the start.
    fn moved(&self, by: Vector) -> Vec<Rect> {
        self.tiles
            .iter()
            .map(|tile| Rect::new(tile.position() + by, tile.size()))
            .collect()
    }

    /// Works out the landing for tiles dragged by `by`. Back at the start
    /// nothing has moved, so tiles that overlapped there stay.
    fn drag_to(&mut self, by: Vector) {
        let to = if by == Vector::ZERO {
            by
        } else {
            free_move(&self.tiles, &self.others, by)
        };
        self.landing = (to != by).then_some(to);
    }

    /// The drag of `ids` ends `by` from the start. MIDI can change a tile's
    /// size during the drag, so the landing is worked out again if `scene`
    /// has other sizes than the start had. The tiles' places are those of
    /// the start: the scene is a step behind.
    fn release(&mut self, scene: &Scene, ids: &[u32], by: Vector) {
        let mut now = Self::new(scene, ids);
        if now.tiles.len() != self.tiles.len() {
            return;
        }
        for (tile, start) in now.tiles.iter_mut().zip(&self.tiles) {
            *tile = Rect::new(start.position(), tile.size());
        }
        if now.tiles != self.tiles || now.others != self.others {
            now.drag_to(by);
            *self = now;
        }
    }

    /// Where the tile `id` stands once its drag ends `by` from the start,
    /// in the size it has in `scene` now.
    pub(super) fn released(&self, scene: &Scene, id: u32, by: Vector) -> Option<Rect> {
        let mut drag = self.clone();
        drag.release(scene, &[id], by);
        drag.stands(by)
    }

    /// Where the tile of a drag of one stands once it is let go, dragged by
    /// `by`.
    pub(super) fn stands(&self, by: Vector) -> Option<Rect> {
        match self.moved(self.landing.unwrap_or(by)).as_slice() {
            &[tile] => Some(tile),
            _ => None,
        }
    }

    /// Where the pointer holds the tile of a drag of one, dragged by `by`,
    /// over other tiles too.
    pub(super) fn held(&self, by: Vector) -> Option<Rect> {
        match self.moved(by).as_slice() {
            &[tile] => Some(tile),
            _ => None,
        }
    }

    /// Where the tiles land, while they are over a place that is not free.
    pub(super) fn landing(&self) -> Vec<Rect> {
        self.landing.map(|by| self.moved(by)).unwrap_or_default()
    }
}

impl CanvasModel<'_> {
    /// The pointer moved to `world` while it drags tiles.
    pub(super) fn drag_tiles(&self, state: &mut CanvasInput, world: Point, out: &mut Reaction) {
        let Interaction::Moving {
            ids, start, applied, ..
        } = &mut state.interaction
        else {
            return;
        };
        let total = world - *start;
        let snapped = Vector::new((total.x / GRID).round() * GRID, (total.y / GRID).round() * GRID);
        if snapped == *applied {
            return;
        }
        let delta = snapped - *applied;
        *applied = snapped;
        // A drag on a panel alone moves nothing. It still cancels the click
        // it started from.
        if self.is_panel() {
            return;
        }
        let ids = ids.clone();
        state
            .tile_drag
            .get_or_insert_with(|| TileDrag::new(self.scene, &ids))
            .drag_to(snapped);
        self.emit(out, CanvasEvent::Move { ids, delta });
        out.redraw();
    }

    /// Puts the tiles of a drag that ends on their landing, before the
    /// gesture's end, so the drag stays one undo step.
    pub(super) fn land_tiles(&self, state: &mut CanvasInput, out: &mut Reaction) {
        if let (Some(mut drag), Interaction::Moving { ids, applied, .. }) = (state.tile_drag.take(), &state.interaction)
        {
            drag.release(self.scene, ids, *applied);
            if let Some(landing) = drag.landing {
                let (ids, delta) = (ids.clone(), landing - *applied);
                self.emit(out, CanvasEvent::Move { ids, delta });
            }
        }
    }

    /// Escape: puts the tiles of a drag back where it began, and ends it.
    pub(super) fn cancel_move(&self, state: &mut CanvasInput, out: &mut Reaction) {
        state.tile_drag = None;
        if let Interaction::Moving { ids, applied, .. } = std::mem::take(&mut state.interaction) {
            if applied != Vector::ZERO && !self.is_panel() {
                let delta = Vector::ZERO - applied;
                self.emit(out, CanvasEvent::Move { ids, delta });
            }
            self.emit(out, CanvasEvent::GestureEnd);
        }
    }

    /// An arrow key with no control focused: moves the selected tiles one
    /// grid step, or ten with Shift, and on in the same direction to the
    /// first free place. Returns whether the key was used.
    pub(super) fn arrow_move(
        &self,
        state: &CanvasInput,
        (key, shift): (Key, bool),
        now: Instant,
        out: &mut Reaction,
    ) -> bool {
        if self.selection.is_empty() || self.is_panel() {
            return false;
        }
        // The pointer has the tiles: a key would move them from under it.
        if !matches!(state.interaction, Interaction::Moving { .. }) {
            let step = if shift { 10.0 } else { 1.0 } * GRID;
            let by = match key {
                Key::Up => Vector::new(0.0, -step),
                Key::Right => Vector::new(step, 0.0),
                Key::Down => Vector::new(0.0, step),
                _ => Vector::new(-step, 0.0),
            };
            let ids: Vec<u32> = self.selection.iter().copied().collect();
            let drag = TileDrag::new(self.scene, &ids);
            let delta = next_free(&drag.tiles, &drag.others, by);
            self.arrow_step(now, out);
            self.emit(out, CanvasEvent::Move { ids, delta });
        }
        out.redraw();
        out.take();
        true
    }

    /// The outline of where dragged tiles land, and of a tile that grew on
    /// its way to its new place, dashed so that it is told
    /// from the solid ring of the selected tiles by more than its place.
    /// Only the tiles in `visible` get one, so its cost follows what is on
    /// screen.
    pub(super) fn landing_outline(&self, state: &CanvasInput, visible: Rect, overlay: &mut Overlay) {
        let p = &self.style;
        let px = 1.0 / state.camera.zoom;
        let [on, off] = p.canvas.marquee_dash;
        let landing = state.tile_drag.iter().flat_map(TileDrag::landing);
        let landing = landing.chain(self.grown_outline(state));
        let dashes: Vec<_> = landing
            .filter(|tile| tile.intersects(visible))
            .flat_map(|tile| {
                overlay::marks::dashed(tile, p.canvas.selection.edge * px, on * px, off * px, p.roles.selection)
            })
            .collect();
        // Under the port margins, so the dashes stop short of a port too.
        // They go in at once, so the edges move one time for all tiles.
        overlay.edges.splice(0..0, dashes);
    }
}

#[cfg(test)]
mod tests;

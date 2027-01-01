//! The magnet (`docs/design/join.md`, The magnet): a tile that is dragged
//! reaches for the nearest neighbour that fits on each side, and once it is
//! let go, or a click has selected it, one button joins both.

use super::*;

/// A tile that was let go: where it stands, and where the pointer was.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Dropped {
    tile: u32,
    /// The tile's place, in world units. The scene has it one look later.
    at: Rect,
    /// The pointer, in world units.
    pointer: Option<Point>,
}

impl Dropped {
    /// A tile that the keys reached, with no pointer on it.
    pub(super) const fn unpointed(tile: u32, at: Rect) -> Self {
        Self {
            tile,
            at,
            pointer: None,
        }
    }
}

/// A neighbour that fits, and how near it is.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Side {
    pub(super) pair: JoinPair,
    /// How strongly its cables show, up to 1 when it is near.
    pub(super) strength: f32,
    /// How far it is, from 0 to 1 at the edge of the range.
    far: f32,
}

/// What a tile at `at` could be joined to.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Pull {
    at: Rect,
    /// The scene the neighbours were found in.
    scene: u64,
    /// The left side and then the right one, of those that fit.
    sides: Vec<Side>,
}

impl Pull {
    /// The neighbours that fit, from left to right.
    pub(super) fn sides(&self) -> &[Side] {
        &self.sides
    }

    /// The cables of each side.
    pub(super) fn pairs(&self) -> Vec<JoinPair> {
        self.sides.iter().map(|side| side.pair.clone()).collect()
    }
}

impl CanvasModel<'_> {
    /// True when the cables of all `pairs` can be made at once.
    pub(super) fn fit_together(&self, pairs: &[JoinPair]) -> bool {
        self.join.together.as_ref().is_none_or(|together| together(pairs))
    }

    /// The nearest neighbour that fits on each side of `tile`, as if it
    /// stood at `at`. `None` when there is none. If the two sides would
    /// close a loop together, only the nearer one is left.
    pub(super) fn pull(&self, tile: u32, at: Rect) -> Option<Pull> {
        let mut sides: Vec<Side> = [false, true]
            .into_iter()
            .filter_map(|right| self.nearest(tile, at, right))
            .collect();
        let pairs: Vec<JoinPair> = sides.iter().map(|side| side.pair.clone()).collect();
        if let [left, right] = sides.as_slice()
            && !self.fit_together(&pairs)
        {
            sides.remove(usize::from(left.far <= right.far));
        }
        (!sides.is_empty()).then_some(Pull {
            at,
            scene: self.scene.generation(),
            sides,
        })
    }

    /// The nearest neighbour that fits on one side of `tile` at `at`.
    fn nearest(&self, tile: u32, at: Rect, right: bool) -> Option<Side> {
        let [across, along] = DARK.canvas.join.magnet;
        let mut near: Vec<(f32, &crate::ModuleView)> = self
            .scene
            .modules()
            .iter()
            .filter(|other| other.id != tile)
            .filter_map(|other| {
                let rect = other.bounds();
                let apart = if right {
                    rect.x - at.x - at.width
                } else {
                    at.x - rect.x - rect.width
                };
                // Ports are inside their tiles' heights, so tiles further
                // apart than the range have no ports within it.
                let level = (rect.y - at.y - at.height).max(at.y - rect.y - rect.height);
                ((0.0..=across).contains(&apart) && level <= along).then(|| (distance(at, rect), other))
            })
            .collect();
        near.sort_by(|(a, one), (b, two)| a.total_cmp(b).then(flow(one.bounds(), two.bounds())));
        near.into_iter().find_map(|(_, other)| {
            let (from, to) = if right { (tile, other.id) } else { (other.id, tile) };
            let pair = self.join_between(from, to)?;
            let far = self.reach_of(&pair, tile, at)?;
            let share = DARK.canvas.join.magnet_near / across;
            let nearness = ((1.0 - far) / (1.0 - share)).clamp(0.0, 1.0);
            let faint = DARK.canvas.join.faint;
            Some(Side {
                pair,
                strength: faint + (1.0 - faint) * nearness,
                far,
            })
        })
    }

    /// How far the ends of `pair` are apart with `tile` at `at`, from 0 to
    /// 1 at the edge of the range. `None` past it, and with another tile
    /// between the ends.
    fn reach_of(&self, pair: &JoinPair, tile: u32, at: Rect) -> Option<f32> {
        let [across, along] = DARK.canvas.join.magnet;
        // The scene may have the dragged tile one step behind.
        let moved = at.position() - self.scene.module(tile)?.bounds().position();
        let (from, to) = pair
            .cables
            .iter()
            .filter_map(|cable| self.join_ends(pair, *cable))
            .map(|(from, to)| {
                if pair.from == tile {
                    (from + moved, to)
                } else {
                    (from, to + moved)
                }
            })
            .min_by(|a, b| (a.0.y - a.1.y).abs().total_cmp(&(b.0.y - b.1.y).abs()))?;
        let level = (from.y - to.y).abs();
        let room = Rect::new(
            Point::new(from.x, from.y.min(to.y)),
            Size::new(to.x - from.x, level.max(1.0)),
        );
        let clear = (self.scene.modules().iter())
            .all(|other| other.id == pair.from || other.id == pair.to || !other.bounds().intersects(room));
        let far = ((to.x - from.x) / across).max(level / along);
        (clear && level <= along).then_some(far.clamp(0.0, 1.0))
    }

    /// What the release of the left button lets go of: the one tile that a
    /// drag moved or a click is on. A click that turned a control is not
    /// one, and a panel has no tiles to join.
    pub(super) fn dropped_tile(&self, state: &CanvasInput, screen: Option<Point>) -> Option<Dropped> {
        let Interaction::Moving {
            ids, applied, click, ..
        } = &state.interaction
        else {
            return None;
        };
        let &[tile] = ids.as_slice() else { return None };
        let at = match &state.tile_drag {
            Some(drag) => drag.released(self.scene, tile, *applied)?,
            None if click.is_none() => self.scene.module(tile)?.bounds(),
            None => return None,
        };
        (!self.is_panel()).then_some(Dropped {
            tile,
            at,
            pointer: screen.map(|screen| state.camera.to_world(screen)),
        })
    }

    /// True while the tile that was let go stands there and is the only one
    /// selected.
    pub(super) fn stands(&self, dropped: Dropped) -> bool {
        self.selection.iter().eq(&[dropped.tile])
            && (self.scene.module(dropped.tile)).is_some_and(|tile| tile.bounds() == dropped.at)
    }

    /// Follows a dragged tile with its cables, and shows the button once
    /// the tile is let go. `ours` says that the canvas has the pointer and
    /// no button is held.
    pub(super) fn sync_magnet(&self, state: &mut CanvasInput, ours: bool, bounds: Rect, out: &mut Reaction) {
        let far = state.camera.zoom < JOIN_ZOOM;
        if let Interaction::Moving { ids, applied, .. } = &state.interaction {
            let at = state.tile_drag.as_ref().and_then(|drag| drag.stands(*applied));
            let (&[tile], Some(at), false) = (ids.as_slice(), at, far) else {
                state.join.pull = None;
                return;
            };
            // Asked once for each grid step of the drag, and again when the
            // tiles change: MIDI can make one larger.
            let scene = self.scene.generation();
            if (state.join.pull.as_ref()).is_none_or(|pull| (pull.at, pull.scene) != (at, scene)) {
                state.join.pull = Some(self.pull(tile, at).unwrap_or(Pull {
                    at,
                    scene,
                    sides: Vec::new(),
                }));
                out.redraw();
            }
            return;
        }
        let Some(dropped) = state.join.dropped else {
            state.join.pull = None;
            return;
        };
        // The scene has the tile in its place one look after the release.
        // Until then the cables stay as they were.
        if self
            .scene
            .module(dropped.tile)
            .is_some_and(|tile| tile.position != dropped.at.position())
        {
            return;
        }
        state.join.dropped = None;
        state.join.pull = None;
        if !ours || far || !self.stands(dropped) {
            return;
        }
        if let Some(pull) = self.pull(dropped.tile, dropped.at) {
            let offer = JoinOffer {
                pairs: pull.pairs(),
                choice: None,
                on_cable: None,
            };
            self.show_join(state, offer, OpenedBy::Drop(dropped), bounds, out);
        }
    }

    /// Where the button goes beside a tile, as the middle of its top edge in
    /// the world: just above the tile, centred on the pointer. With no room
    /// there it goes under the header, clear of ports and controls, and else
    /// under the tile. Never under the pointer, where a double-click would
    /// join by accident.
    pub(super) fn top_beside(&self, state: &CanvasInput, dropped: Dropped, bounds: Rect) -> Option<Point> {
        let tile = self.scene.module(dropped.tile)?;
        let rect = tile.bounds();
        let join = &DARK.canvas.join;
        let zoom = state.camera.zoom;
        let size = Size::new(join.size[0] / zoom, join.size[1] / zoom);
        let clear = join.lift / zoom;
        let half = size.width * 0.5;
        let middle = dropped.pointer.map_or(rect.center_x(), |at| at.x);
        let middle = middle.max(rect.x + half).min(rect.x + rect.width - half);
        let view = state.camera.visible(bounds.size());
        // As `button_on_screen` draws it: inside the canvas.
        let left = (middle - half).min(view.x + view.width - size.width).max(view.x);
        let button = |top: f32| Rect::new(Point::new(left, top), size);
        let map = self.map_in_view(state.camera, bounds).map(|map| {
            let corner = state.camera.to_world(map.position());
            Rect::new(corner, Size::new(map.width / zoom, map.height / zoom))
        });
        let under_pointer = |place: Rect| dropped.pointer.is_some_and(|at| place.expand(clear).contains(at));
        let free = |place: Rect| {
            let shows = place.y >= view.y && place.y + place.height <= view.y + view.height;
            let others = self.scene.modules().iter().filter(|other| other.id != dropped.tile);
            shows
                && !under_pointer(place)
                && !map.is_some_and(|map| map.intersects(place))
                && others.into_iter().all(|other| !other.bounds().intersects(place))
        };
        let on_parts = |place: Rect| {
            let row = |output, count| (0..count).any(move |index| tile.port_row(output, index).intersects(place));
            row(false, tile.inputs.len())
                || row(true, tile.outputs.len())
                || (0..tile.panel.widgets.len())
                    .any(|index| tile.widget_bounds(index).is_some_and(|part| part.intersects(place)))
        };
        let above = button(rect.y - clear - size.height);
        let header = button(rect.y + crate::scene::HEADER);
        let below = button(rect.y + rect.height + clear);
        let place = if free(above) {
            above
        } else if free(header) && !on_parts(header) {
            header
        } else if free(below) {
            below
        } else {
            // Nowhere is free: beside the pointer, on the side with room.
            let at = dropped.pointer.unwrap_or(rect.position());
            let over = at.y - 2.0 * clear - size.height;
            button(if over >= view.y { over } else { at.y + 2.0 * clear })
        };
        Some(Point::new(middle, place.y))
    }
}

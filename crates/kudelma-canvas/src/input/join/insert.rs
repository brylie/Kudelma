//! Inserting a module on a cable (`docs/design/insert-on-cable.md`): a tile
//! that is dragged onto a cable goes into it when it is let go, and the
//! keys offer the cables that the selected tile could go into.
//!
//! An offer to insert is a [`JoinOffer`] with two pairs, from the cable's
//! source to the tile and from the tile to the cable's old end. So it is
//! drawn, chosen, and closed as a join is.

use super::*;
use crate::scene::{CableView, cable_points};

/// The least zoom at which a tile can go into a cable: the edge of the far
/// steps, below which a tile is an icon with no ports. It is less than
/// [`JOIN_ZOOM`], since the player chooses the cable and the preview shows
/// the path (insert-on-cable.md, rule 7).
pub const INSERT_ZOOM: f32 = DARK.detail_zooms().far;

/// Says how the cables would run if a module went into the cable that ends at
/// an input: into the module, and on from it. Empty when it does not fit.
type InsertCheck<'a> = Box<dyn Fn(u32, PortRef) -> Vec<JoinPair> + 'a>;

/// What the app tells the canvas about inserting.
#[derive(Default)]
pub(super) struct InsertAsk<'a> {
    /// See [`CanvasModel::insert_check`]. Without it nothing is offered.
    check: Option<InsertCheck<'a>>,
    /// See [`CanvasModel::insert_request`].
    pub(super) request: u64,
    /// See [`CanvasModel::insert_browser`].
    browser: (u64, Option<(PortRef, Option<Point>)>),
    /// See [`CanvasModel::lit_cable`].
    lit: Option<PortRef>,
}

/// The cable under the tile that is dragged.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Over {
    /// Where the tile was when the cables were looked at.
    at: Rect,
    /// The scene they were looked at in.
    scene: u64,
    /// What letting go would do, if anything.
    offer: Option<JoinOffer>,
}

impl Over {
    /// True when letting go would insert the tile.
    pub(super) fn offers(&self) -> bool {
        self.offer.is_some()
    }
}

/// The output that `cable` leaves.
fn source(cable: &CableView) -> PortRef {
    PortRef {
        module: cable.from.0,
        output: true,
        index: cable.from.1,
    }
}

/// The input that `cable` goes into, which names it: an input has one cable.
fn target(cable: &CableView) -> PortRef {
    PortRef {
        module: cable.to.0,
        output: false,
        index: cable.to.1,
    }
}

/// The box round both rectangles.
fn around(a: Rect, b: Rect) -> Rect {
    let corner = Point::new(a.x.min(b.x), a.y.min(b.y));
    let far = Point::new((a.x + a.width).max(b.x + b.width), (a.y + a.height).max(b.y + b.height));
    Rect::new(corner, Size::new(far.x - corner.x, far.y - corner.y))
}

/// The same line with points no more than a grid step apart, so that a short
/// part of a long cable under a tile's corner is not missed.
fn close_together(points: impl Iterator<Item = Point>) -> impl Iterator<Item = Point> {
    let mut last = None;
    points.flat_map(move |point| {
        let from = last.replace(point).unwrap_or(point);
        let parts = (from.distance(point) / GRID).ceil().max(1.0) as usize;
        (1..=parts).map(move |part| from + (point - from) * (part as f32 / parts as f32))
    })
}

impl<'a> CanvasModel<'a> {
    /// How the cables would run if a module went into the cable that ends
    /// at an input: one pair from the cable's source to the module, and one
    /// from the module to that input's tile. Empty when it does not fit.
    /// Without it, as on a panel, nothing is offered.
    pub fn insert_check(mut self, check: impl Fn(u32, PortRef) -> Vec<JoinPair> + 'a) -> Self {
        self.join.insert.check = Some(Box::new(check));
        self
    }

    /// A number that goes up each time the player asks by Shift+J or the
    /// tile's menu for a cable to insert the tile on.
    pub fn insert_request(mut self, request: u64) -> Self {
        self.join.insert.request = request;
        self
    }

    /// Asks for the module browser for one cable, named by the input it
    /// goes into, each time `request` changes. It opens at the point, in
    /// world units, or at the middle of the cable without one.
    pub fn insert_browser(mut self, (request, cable): (u64, Option<(PortRef, Option<Point>)>)) -> Self {
        self.join.insert.browser = (request, cable);
        self
    }

    /// The cable that stays lit, named by the input it goes into: the one
    /// that the open browser is for.
    pub fn lit_cable(mut self, input: Option<PortRef>) -> Self {
        self.join.insert.lit = input;
        self
    }
}

impl CanvasInput {
    /// What letting go of the tile that is held over a cable would do, if it
    /// fits there.
    pub fn insert_preview(&self) -> Option<&JoinOffer> {
        self.join.over.as_ref()?.offer.as_ref()
    }
}

impl CanvasModel<'_> {
    /// The cable that stays lit for the browser.
    pub(in crate::input) fn lit_input(&self) -> Option<PortRef> {
        self.join.insert.lit
    }

    /// Opens the browser for the cable that the app named, once for each
    /// request.
    pub(super) fn sync_insert_browser(&self, state: &mut CanvasInput, bounds: Rect, out: &mut Reaction) {
        let (request, cable) = self.join.insert.browser;
        let asked = state.join.browser_request.replace(request);
        let Some((input, point)) = cable.filter(|_| asked.is_some_and(|key| key != request)) else {
            return;
        };
        let cable = (self.scene.cables().iter()).find(|cable| target(cable) == input);
        let Some(points) = cable.and_then(|cable| self.points_of(cable)) else {
            return;
        };
        let points: Vec<Point> = points.collect();
        let world = point.unwrap_or(points[points.len() / 2]);
        let spot = Rect::new(world, Size::new(0.0, 0.0));
        self.reveal(state, spot, spot, bounds, out);
        let screen = state.camera.to_screen(world);
        self.emit(
            out,
            CanvasEvent::OpenBrowser {
                placement: BrowserPlacement::Pointer(world),
                on_cable: Some(input),
                at: Point::new(bounds.x + screen.x, bounds.y + screen.y),
                area: bounds,
            },
        );
    }

    /// What inserting `tile` into the cable that ends at `input` would do,
    /// if it fits there.
    fn insert_between(&self, tile: u32, input: PortRef) -> Option<JoinOffer> {
        let pairs = self.join.insert.check.as_ref()?(tile, input);
        (!pairs.is_empty()).then_some(JoinOffer {
            pairs,
            choice: None,
            on_cable: Some(input),
        })
    }

    /// True while `offer`, which goes into the cable that ends at `input`,
    /// is still what the app would do.
    pub(super) fn still_inserts(&self, offer: &JoinOffer, input: PortRef) -> bool {
        let tile = offer.pairs.first().map(|pair| pair.to);
        tile.and_then(|tile| self.insert_between(tile, input))
            .is_some_and(|now| now.pairs == offer.pairs)
    }

    /// The points along `cable`, at the ends of the segments it is drawn as.
    fn points_of(&self, cable: &CableView) -> Option<impl Iterator<Item = Point> + use<>> {
        let ends = (
            self.scene.port_position(source(cable))?,
            self.scene.port_position(target(cable))?,
        );
        Some(cable_points(ends.0, ends.1))
    }

    /// The cable that `tile` lies on with its corner at `at`, if it fits
    /// into one: the nearest to `pointer` of those that run under any part
    /// of it, its title bar and edges too. Where another tile covers a
    /// cable, the player does not see it, so that part does not count.
    fn cable_under(&self, tile: u32, at: Rect, pointer: Point) -> Option<JoinOffer> {
        let covers: Vec<Rect> = (self.scene.modules().iter())
            .filter(|other| other.id != tile)
            .map(crate::ModuleView::bounds)
            .filter(|other| other.intersects(at))
            .collect();
        let mut near: Vec<(f32, PortRef)> = (self.scene.cables().iter())
            .filter(|cable| cable.from.0 != tile && cable.to.0 != tile)
            .filter_map(|cable| {
                let seen = close_together(self.points_of(cable)?)
                    .filter(|point| at.contains(*point) && !covers.iter().any(|cover| cover.contains(*point)));
                let apart = seen.map(|point| point.distance(pointer)).min_by(f32::total_cmp)?;
                Some((apart, target(cable)))
            })
            .collect();
        near.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        near.into_iter().find_map(|(_, input)| self.insert_between(tile, input))
    }

    /// Looks for the cable under the one tile that is dragged, once for each
    /// grid step and again when the patch changes. Returns true while there
    /// is one, so that the magnet keeps away.
    pub(super) fn sync_over(&self, state: &mut CanvasInput, out: &mut Reaction) -> bool {
        let held = match &state.interaction {
            Interaction::Moving {
                ids, start, applied, ..
            } if state.camera.zoom >= INSERT_ZOOM => {
                let tile = (state.tile_drag.as_ref()).and_then(|drag| drag.held(*applied));
                match ids.as_slice() {
                    &[id] => tile.map(|tile| (id, tile, *start + *applied)),
                    _ => None,
                }
            }
            _ => None,
        };
        let Some((tile, at, pointer)) = held else {
            state.join.over = None;
            return false;
        };
        let scene = self.scene.generation();
        if (state.join.over.as_ref()).is_none_or(|over| (over.at, over.scene) != (at, scene)) {
            let offer = self.cable_under(tile, at, pointer);
            state.join.over = Some(Over { at, scene, offer });
            out.redraw();
        }
        state.join.over.as_ref().is_some_and(Over::offers)
    }

    /// The left button let a tile go: wires it into the cable it is on,
    /// inside the drag's gesture, so that the move and the cables are one
    /// undo step. Nothing is offered for a join then.
    pub(in crate::input) fn insert_dropped(&self, state: &mut CanvasInput, out: &mut Reaction) {
        let moving = matches!(state.interaction, Interaction::Moving { .. });
        if let Some(offer) = state.join.over.take().and_then(|over| over.offer)
            && moving
        {
            state.join.dropped = None;
            self.emit(out, CanvasEvent::Join(JoinEvent::Make(offer)));
        }
    }

    /// The cables Shift+J offers: each that the one selected tile fits into,
    /// nearest first. Cables that would go through the tile together, as
    /// the parts of a note do, are one choice.
    pub(super) fn insert_choices(&self) -> Vec<JoinOffer> {
        let mut selected = self.selection.iter().filter_map(|id| self.scene.module(*id));
        let (Some(tile), None) = (selected.next(), selected.next()) else {
            return Vec::new();
        };
        let middle = tile.bounds().center();
        let mut near: Vec<(f32, PortRef)> = (self.scene.cables().iter())
            .filter_map(|cable| {
                let points = self.points_of(cable)?;
                let apart = points.map(|point| point.distance(middle)).min_by(f32::total_cmp)?;
                Some((apart, target(cable)))
            })
            .collect();
        near.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        let mut offers: Vec<JoinOffer> = Vec::new();
        for (_, input) in near {
            if let Some(offer) = self.insert_between(tile.id, input)
                && offers.iter().all(|known| known.pairs != offer.pairs)
            {
                offers.push(offer);
            }
        }
        let count = offers.len();
        for (index, offer) in offers.iter_mut().enumerate() {
            offer.choice = Some(JoinChoice {
                module: None,
                place: index + 1,
                count,
            });
        }
        offers
    }

    /// The part of the canvas that shows what `offer` would do: the tile
    /// and the tiles at the ends of the cable.
    pub(super) fn insert_place(&self, offer: &JoinOffer) -> Option<(Rect, Rect)> {
        let bounds = |id| self.scene.module(id).map(crate::ModuleView::bounds);
        let [into, on] = offer.pairs.as_slice() else {
            return None;
        };
        let tile = bounds(into.to)?;
        let ends = around(bounds(into.from)?, bounds(on.to)?);
        Some((around(tile, ends), tile))
    }

    /// The preview while a tile is dragged over a cable. Its cables go to
    /// where the tile lands, which is not where the pointer holds it when
    /// that place is taken.
    pub(super) fn draw_over(&self, state: &CanvasInput, overlay: &mut Overlay) {
        let Some(offer) = state.join.over.as_ref().and_then(|over| over.offer.as_ref()) else {
            return;
        };
        let tile = offer.pairs.first().map(|pair| pair.to);
        let lands = match &state.interaction {
            Interaction::Moving { applied, .. } => state.tile_drag.as_ref().and_then(|drag| drag.stands(*applied)),
            _ => None,
        };
        let stands = tile.and_then(|tile| self.scene.module(tile)).map(|tile| tile.bounds());
        let moved = match (lands, stands) {
            (Some(lands), Some(stands)) => lands.position() - stands.position(),
            _ => Vector::ZERO,
        };
        self.draw_insert(state, offer, moved, overlay);
    }

    /// What inserting would do: the new cables dashed, the old ones faint,
    /// and a dashed ring round each port that gets a cable. The module's own
    /// ports are drawn `moved` from where the scene has them.
    pub(super) fn draw_insert(&self, state: &CanvasInput, offer: &JoinOffer, moved: Vector, overlay: &mut Overlay) {
        let [into, on] = offer.pairs.as_slice() else {
            return;
        };
        let p = &self.style;
        let px = 1.0 / state.camera.zoom;
        for cable in self.scene.cables() {
            let goes = (into.cables.iter().zip(&on.cables)).any(|(into_cable, on_cable)| {
                cable.from == (into.from, into_cable.0) && cable.to == (on.to, on_cable.1)
            });
            if let (true, Some(a), Some(b)) = (
                goes,
                self.scene.port_position(source(cable)),
                self.scene.port_position(target(cable)),
            ) {
                // A veil in the canvas's colour over the cable, so the quiet
                // cables are not built again.
                let veil = p.surfaces.canvas.faded(1.0 - p.canvas.join.faint);
                let line = Cable::installed(a, b, cable, p);
                let edge = p.canvas.selection.edge;
                overlay
                    .lit
                    .push(line.widened(edge, state.camera.zoom, self.display_scale).solid(veil));
            }
        }
        for pair in [into, on] {
            for &cable in &pair.cables {
                let Some((from, to)) = self.join_ends(pair, cable) else {
                    continue;
                };
                let (from, to) = if pair.to == into.to {
                    (from, to + moved)
                } else {
                    (from + moved, to)
                };
                let output = PortRef {
                    module: pair.from,
                    output: true,
                    index: cable.0,
                };
                let input = PortRef {
                    module: pair.to,
                    output: false,
                    index: cable.1,
                };
                // Both cables have the colour of the old one, or the
                // module's own where it sends another kind.
                if let Some(port) = self.scene.port(output) {
                    overlay.path.push(Cable::new(from, to, p.signal(port.signal), true, p));
                }
                for (port, at) in [(output, from), (input, to)] {
                    let Some(view) = self.scene.port(port) else { continue };
                    let (width, height) = DARK.hover_ring(view.shape, px);
                    let ring = Rect::new(
                        Point::new(at.x - width * 0.5, at.y - height * 0.5),
                        Size::new(width, height),
                    );
                    let [dash, gap] = p.canvas.drop_target_dash;
                    overlay.shapes.extend(overlay::marks::dashed_round(
                        ring,
                        p.canvas.drop_target_width * px,
                        dash * px,
                        gap * px,
                        p.canvas.drop_target,
                    ));
                }
            }
        }
    }
}

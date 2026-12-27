//! Joining two modules with one click (`docs/design/join.md`): the cables
//! two tiles could have, dashed, with one button that makes them.
//!
//! The canvas knows where the tiles are, so it finds the pair: the gap the
//! pointer rests in, or the tile nearest to the selected one. The app knows
//! what the ports are for, so it says which cables the pair could have
//! ([`CanvasModel::join_check`]), and it makes them.

use super::*;
use crate::hover::HOVER_DELAY;
use kudelma_ui::paint::{Align, Quad, Relief, TextPainter, TextRun, TextStyle, Vertical};
use std::cmp::Ordering;

/// The least zoom at which a join is offered (join.md, When it is offered):
/// the names of the ports can be read. It has a size of its own, so it stays
/// when a step of the level of detail moves.
pub const JOIN_ZOOM: f32 = DARK.canvas.join.names / DARK.canvas.text.label;

/// The farthest two tiles stand apart with a gap that offers a join, in
/// world units: 6 grid steps.
const APART: f32 = 6.0 * GRID;

/// What the button says.
const JOIN: &str = "Join";

/// Says which cables could go from one module to another, as pairs of an
/// output's index and an input's. Empty when there is nothing to join.
type JoinCheck<'a> = Box<dyn Fn(u32, u32) -> Vec<(usize, usize)> + 'a>;

/// What the app tells the canvas about joins.
#[derive(Default)]
pub(super) struct JoinAsk<'a> {
    /// See [`CanvasModel::join_check`]. Without it nothing is offered.
    check: Option<JoinCheck<'a>>,
    /// See [`CanvasModel::join_request`].
    pub(super) request: u64,
}

/// The cables a suggestion shows, all from one module to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinOffer {
    /// The module the cables leave.
    pub from: u32,
    /// The module they go into.
    pub to: u32,
    /// Each cable, as its output's index and its input's.
    pub cables: Vec<(usize, usize)>,
    /// Where it stands among the choices, when the keys opened it.
    pub choice: Option<JoinChoice>,
}

/// One of the modules the arrows go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JoinChoice {
    /// The module that is not the selected one.
    pub module: u32,
    /// Its place among the choices, from 1, nearest first.
    pub place: usize,
    /// How many choices there are.
    pub count: usize,
}

/// What happened to the suggestion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JoinEvent {
    /// It shows, or shows another choice.
    Shown(JoinOffer),
    /// It has gone, with nothing joined.
    Closed,
    /// The player asked for one, and nothing fits.
    Nothing,
    /// The player pressed Join or Enter: make these cables.
    Make(JoinOffer),
}

/// What opened the suggestion, which decides when it goes.
#[derive(Debug, Clone, Copy, PartialEq)]
enum OpenedBy {
    /// The pointer, resting in the gap this rectangle covers, in world
    /// units.
    Gap(Rect),
    /// J or the tile's menu.
    Keys,
}

/// The suggestion that shows.
#[derive(Debug, Clone, PartialEq)]
struct Shown {
    offer: JoinOffer,
    by: OpenedBy,
    /// The middle of the button's top edge, in world units.
    top: Point,
    /// The scene the cables were found in.
    scene: u64,
    /// The pointer is on the button.
    hot: bool,
    /// A press on the button is held.
    pressed: bool,
}

/// The gap the pointer rests in, with something to join.
#[derive(Debug, Clone, PartialEq)]
struct Rest {
    offer: JoinOffer,
    /// The gap, in world units.
    gap: Rect,
    scene: u64,
    since: Instant,
    /// It has shown already, so it does not come again until the pointer
    /// has left.
    done: bool,
}

/// The join's part of the canvas's lasting state.
#[derive(Debug, Default)]
pub(super) struct JoinState {
    /// A button is held, wherever it went down.
    held: bool,
    rest: Option<Rest>,
    shown: Option<Shown>,
    /// The last request seen.
    request: Option<u64>,
    /// The camera at the last look, so a pan or a zoom is noticed.
    camera: Option<Camera>,
}

impl JoinState {
    /// When the canvas must wake to show the suggestion.
    pub(super) fn due(&self) -> Option<Instant> {
        // One that the keys opened stays, whatever the pointer rests on.
        if self.shown.as_ref().is_some_and(|shown| shown.by == OpenedBy::Keys) {
            return None;
        }
        let rest = self.rest.as_ref().filter(|rest| !rest.done)?;
        Some(rest.since + HOVER_DELAY)
    }

    /// True while the pointer is in a gap that offers a join, or while a
    /// suggestion shows: hover text would cover the cables and the button.
    pub(super) fn hides_hover_text(&self) -> bool {
        self.rest.is_some() || self.shown.is_some()
    }

    /// True while the pointer is on the button.
    pub(super) fn on_button(&self) -> bool {
        self.shown.as_ref().is_some_and(|shown| shown.hot)
    }

    /// Starts the wait again.
    fn restart(&mut self, now: Instant) {
        if let Some(rest) = &mut self.rest {
            rest.since = now;
        }
    }
}

impl CanvasInput {
    /// The Join button's place in the window, for a canvas at `bounds`,
    /// while a suggestion shows.
    pub fn join_button(&self, bounds: Rect) -> Option<Rect> {
        let shown = self.join.shown.as_ref()?;
        let rect = self.button_on_screen(shown.top, bounds.size());
        Some(Rect::new(Point::new(bounds.x + rect.x, bounds.y + rect.y), rect.size()))
    }

    /// The button with its top's middle at `top` in the world, kept inside
    /// a canvas of `size`. It has one size on screen at every zoom.
    fn button_on_screen(&self, top: Point, size: Size) -> Rect {
        let [width, height] = DARK.canvas.join.size;
        let at = self.camera.to_screen(top);
        Rect::new(
            Point::new(
                (at.x - width * 0.5).clamp(0.0, (size.width - width).max(0.0)),
                at.y.clamp(0.0, (size.height - height).max(0.0)),
            ),
            Size::new(width, height),
        )
    }
}

/// How far two rectangles stand apart.
fn distance(a: Rect, b: Rect) -> f32 {
    let x = (b.x - a.x - a.width).max(a.x - b.x - b.width).max(0.0);
    let y = (b.y - a.y - a.height).max(a.y - b.y - b.height).max(0.0);
    x.hypot(y)
}

/// Orders tiles from left to right, then from the top: the way a signal
/// flows on the canvas.
fn flow(a: Rect, b: Rect) -> Ordering {
    a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y))
}

impl<'a> CanvasModel<'a> {
    /// Which cables a join would make from one module to another. The
    /// canvas asks only for tiles it could offer, and shows what it is
    /// told. Without it, as on a panel, nothing is offered.
    pub fn join_check(mut self, check: impl Fn(u32, u32) -> Vec<(usize, usize)> + 'a) -> Self {
        self.join.check = Some(Box::new(check));
        self
    }

    /// A number that goes up each time the player asks for a join by J or
    /// the tile's menu. The canvas opens the suggestion when it changes.
    pub fn join_request(mut self, request: u64) -> Self {
        self.join.request = request;
        self
    }
}

impl CanvasModel<'_> {
    /// The cables from `from` to `to`, if there are any to make.
    fn join_between(&self, from: u32, to: u32) -> Option<JoinOffer> {
        let cables = self.join.check.as_ref()?(from, to);
        (!cables.is_empty()).then_some(JoinOffer {
            from,
            to,
            cables,
            choice: None,
        })
    }

    /// The room between `left` and the tile `right` beside it: as high as
    /// both share, and as wide as they stand apart. `None` when they stand
    /// too far apart, share no height, or have a tile between them.
    fn gap_between(&self, left: &crate::ModuleView, right: &crate::ModuleView) -> Option<Rect> {
        let (l, r) = (left.bounds(), right.bounds());
        let start = l.x + l.width;
        let top = l.y.max(r.y);
        let gap = Rect::new(
            Point::new(start, top),
            Size::new(r.x - start, (l.y + l.height).min(r.y + r.height) - top),
        );
        let near = (0.0..=APART).contains(&gap.width) && gap.height > 0.0;
        let clear = || {
            self.scene
                .modules()
                .iter()
                .all(|tile| tile.id == left.id || tile.id == right.id || !tile.bounds().intersects(gap))
        };
        (near && clear()).then_some(gap)
    }

    /// The gap at `world`, with the tiles on its left and its right. A gap
    /// that is narrow on screen reaches over both tiles' edges by the same
    /// amount. Nothing below [`JOIN_ZOOM`].
    fn gap_at(&self, state: &CanvasInput, world: Point) -> Option<(u32, u32, Rect)> {
        if self.is_panel() || state.camera.zoom < JOIN_ZOOM {
            return None;
        }
        let least = DARK.canvas.join.gap / state.camera.zoom;
        let level = |tile: &&crate::ModuleView| {
            let rect = tile.bounds();
            (rect.y..=rect.y + rect.height).contains(&world.y)
        };
        let reach = APART + least;
        let tiles = self.scene.modules();
        let lefts = tiles.iter().filter(level).filter(|tile| {
            let rect = tile.bounds();
            (world.x - rect.x - rect.width).abs() <= reach
        });
        lefts
            .flat_map(|left| {
                tiles
                    .iter()
                    .filter(level)
                    .filter(|right| right.id != left.id && (right.bounds().x - world.x).abs() <= reach)
                    .filter_map(move |right| Some((left.id, right.id, self.gap_between(left, right)?)))
            })
            .filter_map(|(left, right, gap)| {
                let over = ((least - gap.width) * 0.5).max(0.0);
                let wide = Rect::new(
                    Point::new(gap.x - over, gap.y),
                    Size::new(gap.width + 2.0 * over, gap.height),
                );
                wide.contains(world).then_some((left, right, wide))
            })
            .min_by(|a, b| {
                let off = |gap: Rect| (gap.center_x() - world.x).abs();
                off(a.2).total_cmp(&off(b.2))
            })
    }

    /// True when nothing under `world` comes before the gap between `left`
    /// and `right`: no cable, no jack's own shape, no port's row inside its
    /// tile, and no control.
    fn gap_is_free(&self, state: &CanvasInput, world: Point, left: u32, right: u32) -> bool {
        match self.hit(state, world) {
            Hit::Nothing => true,
            Hit::Module(id) => (id == left || id == right) && self.resize_at(state, world).is_none(),
            Hit::Port(port) => {
                let (Some(tile), Some(view), Some(jack)) = (
                    self.scene.module(port.module),
                    self.scene.port(port),
                    self.scene.port_position(port),
                ) else {
                    return false;
                };
                jack.distance(world) > DARK.jack_reach(view.shape)
                    && !tile.port_row(port.output, port.index).contains(world)
            }
            _ => false,
        }
    }

    /// The gap under the pointer at `screen`, and what it offers. `kept` is
    /// what the last look found, so the app is asked only once for a gap.
    fn rest_at(&self, state: &CanvasInput, screen: Point, kept: Option<Rest>, now: Instant) -> Option<Rest> {
        let world = state.camera.to_world(screen);
        let (left, right, gap) = self.gap_at(state, world)?;
        if !self.gap_is_free(state, world, left, right) {
            return None;
        }
        let scene = self.scene.generation();
        let same = kept.filter(|rest| (rest.offer.from, rest.offer.to) == (left, right));
        match same {
            Some(rest) if rest.scene == scene => Some(rest),
            same => {
                let offer = self.join_between(left, right)?;
                let (since, done) = same.map_or((now, false), |rest| (rest.since, rest.done));
                Some(Rest {
                    offer,
                    gap,
                    scene,
                    since,
                    done,
                })
            }
        }
    }

    /// The joins J offers. With one tile selected: with each other tile
    /// that fits, nearest first. With two: the one between them. The tile
    /// more to the left sends, as in a gap.
    fn join_choices(&self) -> Vec<JoinOffer> {
        let mut selected = self.selection.iter().filter_map(|id| self.scene.module(*id));
        let (Some(first), second, None) = (selected.next(), selected.next(), selected.next()) else {
            return Vec::new();
        };
        let here = first.bounds();
        let mut others: Vec<&crate::ModuleView> = match second {
            Some(second) => vec![second],
            None => self.scene.modules().iter().filter(|tile| tile.id != first.id).collect(),
        };
        others.sort_by(|a, b| {
            let (a, b) = (a.bounds(), b.bounds());
            distance(here, a).total_cmp(&distance(here, b)).then(flow(a, b))
        });
        let mut offers: Vec<JoinOffer> = others
            .into_iter()
            .filter_map(|other| {
                let sends = flow(here, other.bounds()).then(first.id.cmp(&other.id)).is_lt();
                let (from, to) = if sends {
                    (first.id, other.id)
                } else {
                    (other.id, first.id)
                };
                // Between two selected tiles, the one that takes is named.
                let module = if second.is_some() { to } else { other.id };
                let mut offer = self.join_between(from, to)?;
                offer.choice = Some(JoinChoice {
                    module,
                    place: 0,
                    count: 0,
                });
                Some(offer)
            })
            .collect();
        let count = offers.len();
        for (index, choice) in offers.iter_mut().filter_map(|offer| offer.choice.as_mut()).enumerate() {
            (choice.place, choice.count) = (index + 1, count);
        }
        offers
    }

    /// Where the ends of a cable of `offer` are, in the world.
    fn join_ends(&self, offer: &JoinOffer, (output, input): (usize, usize)) -> Option<(Point, Point)> {
        let port = |module, output, index| self.scene.port_position(PortRef { module, output, index });
        Some((port(offer.from, true, output)?, port(offer.to, false, input)?))
    }

    /// Where the button goes, as the middle of its top edge in the world:
    /// between the two jack columns, under the lowest cable. In a gap too
    /// narrow for it, it goes one row lower, so that it covers no jack of
    /// the next row.
    fn join_button_top(&self, state: &CanvasInput, offer: &JoinOffer) -> Option<Point> {
        let join = &DARK.canvas.join;
        let zoom = state.camera.zoom;
        let ends: Vec<(Point, Point)> = offer
            .cables
            .iter()
            .filter_map(|cable| self.join_ends(offer, *cable))
            .collect();
        let (from, to) = *ends.first()?;
        let lowest = ends.iter().map(|(a, b)| a.y.max(b.y)).fold(f32::MIN, f32::max);
        let jack = DARK.canvas.jack.pill[1];
        let fits = (to.x - from.x - jack) * zoom >= join.size[0];
        let down = if fits { 0.0 } else { crate::scene::ROW };
        Some(Point::new(
            (from.x + to.x) * 0.5,
            lowest + down + jack * 0.5 + join.clear / zoom,
        ))
    }

    /// Shows `offer`, and reports it.
    fn show_join(&self, state: &mut CanvasInput, offer: JoinOffer, by: OpenedBy, out: &mut Reaction) {
        let Some(top) = self.join_button_top(state, &offer) else {
            return;
        };
        self.emit(out, CanvasEvent::Join(JoinEvent::Shown(offer.clone())));
        state.join.shown = Some(Shown {
            offer,
            by,
            top,
            scene: self.scene.generation(),
            hot: false,
            pressed: false,
        });
        out.redraw();
    }

    /// Takes the suggestion away with nothing joined, and reports it.
    fn close_join(&self, state: &mut CanvasInput, out: &mut Reaction) {
        if state.join.shown.take().is_some() {
            self.emit(out, CanvasEvent::Join(JoinEvent::Closed));
            out.redraw();
        }
    }

    /// Joins what the suggestion shows.
    fn make_join(&self, state: &mut CanvasInput, out: &mut Reaction) {
        if let Some(shown) = state.join.shown.take() {
            self.emit(out, CanvasEvent::Join(JoinEvent::Make(shown.offer)));
            out.redraw();
        }
    }

    /// Shows the choice `step` places after the one that shows, or the
    /// first one, and brings its tile into view. The choices go round.
    fn step_join(&self, state: &mut CanvasInput, step: isize, bounds: Rect, out: &mut Reaction) {
        let offers = self.join_choices();
        if offers.is_empty() {
            self.close_join(state, out);
            self.emit(out, CanvasEvent::Join(JoinEvent::Nothing));
            return;
        }
        let shown = state.join.shown.as_ref().and_then(|shown| shown.offer.choice);
        let at = shown.and_then(|shown| {
            offers
                .iter()
                .position(|offer| offer.choice.is_some_and(|choice| choice.module == shown.module))
        });
        let next = at.map_or(0, |at| (at as isize + step).rem_euclid(offers.len() as isize) as usize);
        let Some(offer) = offers.into_iter().nth(next) else {
            return;
        };
        let other = offer.choice.and_then(|choice| self.scene.module(choice.module));
        if let Some(rect) = other.map(crate::ModuleView::bounds) {
            self.reveal(state, rect, rect, bounds, out);
        }
        self.show_join(state, offer, OpenedBy::Keys, out);
    }

    /// The join's own keys and presses, before the canvas's. True when the
    /// event was the join's, and nothing else may have it.
    pub(super) fn join_event(
        &self,
        state: &mut CanvasInput,
        event: Option<&Event>,
        screen: Option<Point>,
        bounds: Rect,
        now: Instant,
        out: &mut Reaction,
    ) -> bool {
        let on_button = screen
            .zip(state.join.shown.as_ref())
            .is_some_and(|(at, shown)| state.button_on_screen(shown.top, bounds.size()).contains(at));
        match event {
            Some(Event::Pointer(PointerEvent::Pressed(PointerButton::Left))) if on_button => {
                if let Some(shown) = &mut state.join.shown {
                    shown.pressed = true;
                }
            }
            Some(Event::Pointer(PointerEvent::Pressed(_))) => {
                state.join.held = true;
                state.join.restart(now);
                self.close_join(state, out);
                return false;
            }
            Some(Event::Pointer(PointerEvent::Released(button))) => {
                state.join.held = false;
                state.join.restart(now);
                let pressed = state
                    .join
                    .shown
                    .as_mut()
                    .is_some_and(|shown| *button == PointerButton::Left && std::mem::take(&mut shown.pressed));
                if !pressed {
                    return false;
                }
                // Let go away from the button, a press does nothing
                // (WCAG 2.2, SC 2.5.2).
                if on_button {
                    self.make_join(state, out);
                }
            }
            Some(Event::Pointer(PointerEvent::Moved)) => {
                let Some(shown) = &mut state.join.shown else {
                    return false;
                };
                let changed = std::mem::replace(&mut shown.hot, on_button) != on_button;
                if !on_button && !shown.pressed {
                    return false;
                }
                state.cursor = screen.map(|at| state.camera.to_world(at));
                if state.hover.take().is_some() || changed {
                    out.redraw();
                }
                return true;
            }
            Some(Event::Pointer(PointerEvent::Scrolled(_))) => {
                state.join.restart(now);
                return false;
            }
            Some(Event::Pointer(PointerEvent::Lost) | Event::WindowUnfocused) => {
                state.join.held = false;
                self.close_join(state, out);
                return false;
            }
            Some(Event::Key(KeyEvent::Pressed { key, modifiers, .. })) if state.join.shown.is_some() => {
                return self.join_key(state, *key, *modifiers, bounds, out);
            }
            _ => return false,
        }
        out.redraw();
        out.take();
        true
    }

    /// A key while a suggestion shows. Escape leaves. The arrows and Enter
    /// are the join's only when the keys opened it, and any other key then
    /// closes it and does what it always does.
    fn join_key(
        &self,
        state: &mut CanvasInput,
        key: Key,
        modifiers: Modifiers,
        bounds: Rect,
        out: &mut Reaction,
    ) -> bool {
        let by_keys = state
            .join
            .shown
            .as_ref()
            .is_some_and(|shown| shown.by == OpenedBy::Keys);
        let plain = modifiers == Modifiers::NONE;
        match key {
            Key::Modifier => return false,
            Key::Escape if plain => {
                if let Some(rest) = &mut state.join.rest {
                    rest.done = true;
                }
                self.close_join(state, out);
            }
            Key::Left if plain && by_keys => self.step_join(state, -1, bounds, out),
            Key::Right if plain && by_keys => self.step_join(state, 1, bounds, out),
            Key::Enter if plain && by_keys => self.make_join(state, out),
            _ => {
                if by_keys {
                    self.close_join(state, out);
                }
                return false;
            }
        }
        out.take();
        true
    }

    /// Brings the suggestion up to date after an event: opens the one the
    /// app asked for, closes the one that no longer holds, and shows the
    /// one whose wait is over. `screen` is the pointer's place in the
    /// canvas, or `None` when it is not over it.
    pub(super) fn sync_join(
        &self,
        state: &mut CanvasInput,
        screen: Option<Point>,
        bounds: Rect,
        now: Instant,
        out: &mut Reaction,
    ) {
        if self.join.check.is_none() {
            return;
        }
        let asked = state.join.request.replace(self.join.request);
        if asked.is_some_and(|key| key != self.join.request) {
            self.close_join(state, out);
            self.step_join(state, 0, bounds, out);
        }
        let ours = self.focus_policy.interactive && !state.focus.has_overlay() && state.icons.is_none();
        let moved = state.join.camera.replace(state.camera) != Some(state.camera);
        if !self.join_stays(state, screen, bounds, ours, moved) {
            self.close_join(state, out);
        }
        let free = ours && !state.join.held && matches!(state.interaction, Interaction::Idle);
        let kept = state.join.rest.take();
        state.join.rest = screen
            .filter(|_| free)
            .and_then(|at| self.rest_at(state, at, kept, now));
        if moved {
            state.join.restart(now);
        }
        let by_keys = state.join.shown.as_ref().is_some_and(|s| s.by == OpenedBy::Keys);
        if let Some(rest) = &mut state.join.rest
            && !rest.done
            && !by_keys
            && now >= rest.since + HOVER_DELAY
        {
            rest.done = true;
            let (offer, gap) = (rest.offer.clone(), rest.gap);
            self.show_join(state, offer, OpenedBy::Gap(gap), out);
        }
    }

    /// True while what shows still holds: the app would give the same
    /// cables, and the pointer is near enough for one that it opened.
    fn join_stays(
        &self,
        state: &mut CanvasInput,
        screen: Option<Point>,
        bounds: Rect,
        ours: bool,
        moved: bool,
    ) -> bool {
        let Some(shown) = &state.join.shown else {
            return true;
        };
        let scene = self.scene.generation();
        if shown.scene != scene {
            let now = self.join_between(shown.offer.from, shown.offer.to);
            if now.is_none_or(|now| now.cables != shown.offer.cables) {
                return false;
            }
        }
        let near = match shown.by {
            OpenedBy::Keys => state.camera.zoom >= JOIN_ZOOM,
            OpenedBy::Gap(gap) => {
                let reach = DARK.canvas.join.reach;
                let corner = state.camera.to_screen(gap.position());
                let zoom = state.camera.zoom;
                let gap = Rect::new(corner, Size::new(gap.width * zoom, gap.height * zoom));
                let button = state.button_on_screen(shown.top, bounds.size());
                !moved && screen.is_some_and(|at| gap.expand(reach).contains(at) || button.expand(reach).contains(at))
            }
        };
        if let Some(shown) = &mut state.join.shown {
            shown.scene = scene;
        }
        ours && near
    }

    /// The dashed cables of the suggestion, over the tiles.
    pub(super) fn draw_join(&self, state: &CanvasInput, overlay: &mut Overlay) {
        let Some(shown) = &state.join.shown else {
            return;
        };
        for &cable in &shown.offer.cables {
            let output = PortRef {
                module: shown.offer.from,
                output: true,
                index: cable.0,
            };
            if let Some((from, to)) = self.join_ends(&shown.offer, cable)
                && let Some(port) = self.scene.port(output)
            {
                let colour = self.style.signal(port.signal);
                overlay.cables.push(Cable::new(from, to, colour, true, self.style));
            }
        }
    }

    /// Paints the Join button.
    pub(super) fn paint_join(&self, state: &CanvasInput, bounds: Rect, painter: &mut dyn TextPainter) {
        let (Some(shown), Some(rect)) = (&state.join.shown, state.join_button(bounds)) else {
            return;
        };
        let role = &self.style.buttons.secondary;
        let look = match (shown.hot, shown.pressed) {
            (true, true) => &role.pressed,
            (true, false) => &role.hovered,
            _ => &role.normal,
        };
        let join = &self.style.canvas.join;
        painter.begin_layer(bounds);
        painter.quad(Quad {
            rect,
            fill: look.fill,
            border: self.style.surfaces.control_edge,
            border_width: join.edge,
            radius: join.radius,
            angle: 0.0,
            relief: if look.sink > 0.0 {
                Relief::sunk(look.sink)
            } else {
                Relief::raised(look.shade, look.light)
            },
        });
        painter.text(&TextRun {
            text: JOIN,
            anchor: rect.center(),
            bounds: rect.size(),
            align: Align::Center,
            vertical: Vertical::Center,
            style: TextStyle {
                size: join.text,
                line_height: self.style.type_scale.line_height,
                weight: join.weight,
            },
            wrap: false,
            colour: look.text,
            clip: bounds,
        });
        painter.end_layer();
    }
}
